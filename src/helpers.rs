// This file contains helper functions used in main.rs (SLH-DSA experiments)
// Adapted from the Falcon helpers (courtesy of https://github.com/bsaviozz/subxt-dilithium).
use subxt::{OnlineClient, PolkadotConfig};
use subxt::ext::scale_value::Composite;
use subxt::utils::AccountId32;
use subxt::ext::futures::StreamExt;

use subxt_signer::sr25519::Keypair as Sr25519Keypair;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use subxt::backend::rpc::rpc_params;
use serde_json::Value;
use subxt::backend::rpc::RpcClient;

use subxt::tx::TxStatus;


// This is the metadata file of the running node, generated using:
//   subxt metadata --url ws://127.0.0.1:9944 > solochain_metadata.scale
// IMPORTANT: regenerate it from the running SLH-DSA node. Its MultiSignature type
// differs from the Falcon node's, so reusing the old file will give wrong types.
#[subxt::subxt(runtime_metadata_path = "solochain_metadata.scale")]
pub mod polkadot_testnet {}


// Wrap AccountId32 as MultiAddress::Id(...) for dynamic transaction
pub fn dest_multiaddress_id(dest: &AccountId32) -> subxt::dynamic::Value {
    let dest_bytes: &[u8] = dest.as_ref();
    subxt::dynamic::Value::variant(
        "Id",
        Composite::unnamed(vec![subxt::dynamic::Value::from_bytes(dest_bytes.to_vec())]),
    )
}

pub fn summarize_us(mut xs: Vec<u128>) {
    xs.sort_unstable();
    let n = xs.len();
    let p = |q: f64| -> u128 {
        if n == 0 { return 0; }
        let idx = ((q * (n as f64 - 1.0)).round() as usize).min(n - 1);
        xs[idx]
    };
    let sum: u128 = xs.iter().copied().sum();
    let mean = if n == 0 { 0.0 } else { sum as f64 / n as f64 };

    println!("n={} mean_us={} p50_us={} p95_us={} p99_us={}",
        n, mean, p(0.50), p(0.95), p(0.99)
    );
}

// The function to fund the account (waits until the transfer is finalized)
pub async fn fund_account(
    api: &OnlineClient<PolkadotConfig>,
    from: &Sr25519Keypair,      // Alice
    to: &AccountId32,           // any scheme's derived AccountId32
    amount: u128,
) -> Result<(), Box<dyn std::error::Error>> {
    let tx = subxt::dynamic::tx(
        "Balances",
        "transfer_allow_death",
        vec![
            dest_multiaddress_id(to),
            subxt::dynamic::Value::u128(amount),
        ],
    );

    let signed = api.tx().create_signed(&tx, from, Default::default()).await?;
    let mut progress = signed.submit_and_watch().await?;

    while let Some(status) = progress.next().await {
        match status? {
            TxStatus::InFinalizedBlock(_) => break,
            TxStatus::Error { message }
            | TxStatus::Invalid { message }
            | TxStatus::Dropped { message } => return Err(message.into()),
            _ => {}
        }
    }
    Ok(())
}


pub async fn free_balance(
    api: &OnlineClient<PolkadotConfig>,
    label: &str,
    account: &AccountId32,
) -> Result<(), Box<dyn std::error::Error>> {
    const PAS_UNITS: u128 = 10_000_000_000;

    let storage = api.storage().at_latest().await?;

    let addr = polkadot_testnet::storage()
        .system()
        .account();

    let account_info = storage
        .fetch(&addr, (account.clone(),))
        .await?;

    let info = account_info.decode()?;

    println!(
        "{} Free Balance: {} ({} PAS)",
        label,
        info.data.free,
        info.data.free as f64 / PAS_UNITS as f64
    );

    Ok(())
}


// CSV files
pub fn csv_open_append_keygen(path: &str) -> Result<std::fs::File, Box<dyn std::error::Error>> {
    let exists = Path::new(path).exists();
    let mut f = OpenOptions::new().create(true).append(true).open(path)?;
    if !exists {
        writeln!(f, "iter,keygen_us")?;
    }
    Ok(f)
}

pub fn csv_open_append_sign(path: &str) -> Result<std::fs::File, Box<dyn std::error::Error>> {
    let exists = Path::new(path).exists();
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;

    if !exists {
        writeln!(f, "iter,sign_us")?;
    }

    Ok(f)
}

pub fn csv_open_append(path: &str) -> Result<std::fs::File, Box<dyn std::error::Error>> {
    let exists = Path::new(path).exists();
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;

    if !exists {
        writeln!(
            f,
            "iter,included_us,finalized_us,all_included_us,all_finalized_us"
        )?;
    }

    Ok(f)
}

// Function to print the key / signature sizes of one SLH-DSA variant.
// (The sizes are measured from the real signer output, not hard-coded.)
pub fn print_slh_dsa_sizes(
    label: &str,
    pub_len: usize,
    sig_len: usize,
    pk_in_sig_bundle_len: usize,
    account: &AccountId32,
) {
    println!("KEY / SIG SIZE (bytes)");
    println!(
        "{}: pub={}  sig={}  pk_in_sig_bundle={}  account_id={}",
        label,
        pub_len,
        sig_len,
        pk_in_sig_bundle_len,
        <AccountId32 as AsRef<[u8]>>::as_ref(account).len(),
    );
}

pub async fn account_nonce(
    api: &OnlineClient<PolkadotConfig>,
    account: &AccountId32,
) -> Result<u32, Box<dyn std::error::Error>> {
    let storage = api.storage().at_latest().await?;
    let addr = polkadot_testnet::storage().system().account();

    let account_info = storage.fetch(&addr, (account.clone(),)).await?;
    let info = account_info.decode()?;

    Ok(info.nonce)
}

pub async fn payment_query_info_ref_time(
    rpc_client: &RpcClient,
    extrinsic_bytes: &[u8],
) -> Result<u64, Box<dyn std::error::Error>> {
    let hex_xt = format!("0x{}", hex::encode(extrinsic_bytes));

    let v: Value = rpc_client
        .request("payment_queryInfo", rpc_params![hex_xt, Value::Null])
        .await?;

    let w = v.get("weight").ok_or("payment_queryInfo: missing weight")?;
    let rt = w
        .get("refTime")
        .or_else(|| w.get("ref_time"))
        .ok_or("payment_queryInfo: missing refTime/ref_time")?;

    let ref_time = if let Some(u) = rt.as_u64() {
        u
    } else if let Some(s) = rt.as_str() {
        s.parse::<u64>()?
    } else {
        return Err("payment_queryInfo: ref_time not u64/string".into());
    };

    Ok(ref_time)
}
