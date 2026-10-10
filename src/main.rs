// SLH-DSA experiments. 
//   cargo run --release -- <variant>
//
// Variants: sha2-128s sha2-128f sha2-192s sha2-192f sha2-256s sha2-256f
//           shake-128s shake-128f shake-192s shake-192f shake-256s shake-256f
//
// Example:
//   cargo run --release -- sha2-128s
//


#![allow(unused_imports)]
#![allow(dead_code)]

mod helpers;
mod measuring_functions;

use std::env;
use std::error::Error;
use std::str::FromStr;
use std::time::Instant;

use subxt::backend::rpc::RpcClient;
use subxt::config::Header;
use subxt::tx::Signer as SubxtSigner;
use subxt::utils::AccountId32;
use subxt::{OnlineClient, PolkadotConfig};
use subxt_signer::sr25519::Keypair as Sr25519Keypair;
use subxt_signer::SecretUri;

use crate::helpers::*;
use crate::measuring_functions::*;

use subxt_signer::slh_dsa_sha2_128s::SlhDsaSha2128sSigner;
use subxt_signer::slh_dsa_sha2_128f::SlhDsaSha2128fSigner;
use subxt_signer::slh_dsa_sha2_192s::SlhDsaSha2192sSigner;
use subxt_signer::slh_dsa_sha2_192f::SlhDsaSha2192fSigner;
use subxt_signer::slh_dsa_sha2_256s::SlhDsaSha2256sSigner;
use subxt_signer::slh_dsa_sha2_256f::SlhDsaSha2256fSigner;
use subxt_signer::slh_dsa_shake_128s::SlhDsaShake128sSigner;
use subxt_signer::slh_dsa_shake_128f::SlhDsaShake128fSigner;
use subxt_signer::slh_dsa_shake_192s::SlhDsaShake192sSigner;
use subxt_signer::slh_dsa_shake_192f::SlhDsaShake192fSigner;
use subxt_signer::slh_dsa_shake_256s::SlhDsaShake256sSigner;
use subxt_signer::slh_dsa_shake_256f::SlhDsaShake256fSigner;


// account for every variant (different public key).
const SEED32: [u8; 32] = *b"99995678901234567890123456789999";

// For reference 1 coin = 1_000_000_000_000 units.
// Funding: 10 coins. SLH-DSA extrinsics are large, so fees are higher than for sr25519.
// If you ever see "Inability to pay some fees", raise this.
const FUND_AMOUNT: u128 = 10_000_000_000_000;
// Amount moved per transfer (sender -> Alice). 

const AMOUNT: u128 = 1_000_000;

// Iteration counts (fixed).
const LEDGER_ITERS: usize = 1000; // real transactions: sign -> submit -> in block -> finalized
const KEYGEN_ITERS: usize = 1000; // keypair generations from a seed
const SIGN_ITERS: usize = 1000; // pure signing operations (no network)
const XT_ITERS: usize = 1000; // extrinsics built + signed (not submitted) for size / weight

struct Ctx<'a> {
    api: &'a OnlineClient<PolkadotConfig>,
    rpc_client: &'a RpcClient,
    alice: &'a Sr25519Keypair,
    alice_account: &'a AccountId32,
}


// from_seed / public_key / sign / account_id are inherent methods on each signer
trait SlhVariant: SubxtSigner<PolkadotConfig> + Sized {
    /// CLI name, e.g. "sha2-128s"
    const NAME: &'static str;
    /// Deterministic keypair generation from a 32-byte seed.
    fn new(seed: [u8; 32]) -> Self;
    /// AccountId32 = blake2_256(public key)
    fn account(&self) -> AccountId32;
    /// (public key len, signature len, public key len embedded in the signature bundle)
    fn sizes(&self, msg: &[u8]) -> (usize, usize, usize);
}


macro_rules! impl_slh_variants {
    ($($ty:ty => $name:literal),* $(,)?) => {
        $(
            impl SlhVariant for $ty {
                const NAME: &'static str = $name;
                fn new(seed: [u8; 32]) -> Self {
                    <$ty>::from_seed(seed)
                }
                fn account(&self) -> AccountId32 {
                    <$ty>::account_id(self)
                }
                fn sizes(&self, msg: &[u8]) -> (usize, usize, usize) {
                    let bundle = <$ty>::sign(self, msg);
                    (
                        <$ty>::public_key(self).len(),
                        bundle.signature.len(),
                        bundle.public.len(),
                    )
                }
            }
        )*

        const VARIANT_NAMES: &[&str] = &[$($name),*];


        async fn run_by_name(name: &str, ctx: &Ctx<'_>) -> Result<bool, Box<dyn Error>> {
            $(
                if name == $name {
                    run_variant::<$ty>(ctx).await?;
                    return Ok(true);
                }
            )*
            Ok(false)
        }
    };
}

impl_slh_variants! {
    SlhDsaSha2128sSigner  => "sha2-128s",
    SlhDsaSha2128fSigner  => "sha2-128f",
    SlhDsaSha2192sSigner  => "sha2-192s",
    SlhDsaSha2192fSigner  => "sha2-192f",
    SlhDsaSha2256sSigner  => "sha2-256s",
    SlhDsaSha2256fSigner  => "sha2-256f",
    SlhDsaShake128sSigner => "shake-128s",
    SlhDsaShake128fSigner => "shake-128f",
    SlhDsaShake192sSigner => "shake-192s",
    SlhDsaShake192fSigner => "shake-192f",
    SlhDsaShake256sSigner => "shake-256s",
    SlhDsaShake256fSigner => "shake-256f",
}

fn print_usage() {
    eprintln!("Usage: cargo run --release -- <variant>");
    eprintln!("Variants: {}", VARIANT_NAMES.join(" "));
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // Exactly one CLI argument: the variant name. 
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        print_usage();
        std::process::exit(1);
    }

    let selection = args[1].to_lowercase();
    if !VARIANT_NAMES.iter().any(|n| *n == selection) {
        eprintln!("Unknown variant '{}'", args[1]);
        print_usage();
        std::process::exit(1);
    }

    let url = "ws://127.0.0.1:9944";

    // 1. Connect to node, this snippet will check if a node is running and can be connected

    let rpc_client = RpcClient::from_url(url).await?;
    let api = OnlineClient::<PolkadotConfig>::from_rpc_client(rpc_client.clone()).await?;

    println!("Connected to node");

    // 2. Get latest block info

    let block = api.blocks().at_latest().await?;
    let header = block.header();

    println!("Block number: {}", header.number);
    println!("Block hash: 0x{}", hex::encode(block.hash().as_ref()));

    // Alice is the funder (genesis account)

    let alice = Sr25519Keypair::from_uri(&SecretUri::from_str("//Alice")?)?;
    let alice_account: AccountId32 = alice.public_key().into();

    let ctx = Ctx {
        api: &api,
        rpc_client: &rpc_client,
        alice: &alice,
        alice_account: &alice_account,
    };

    if !run_by_name(&selection, &ctx).await? {
        eprintln!("Unknown variant '{selection}'");
        std::process::exit(1);
    }

    println!("\n Experiment finished");
    Ok(())
}


async fn run_variant<S: SlhVariant>(ctx: &Ctx<'_>) -> Result<(), Box<dyn Error>> {
    let name = S::NAME; // e.g. "sha2-128s"
    let tag = name.replace('-', "_"); // e.g. "sha2_128s" (used in csv file names)
    let label = format!("SLH-DSA-{}", name.to_uppercase());

    println!("\n==================================================");
    println!("  {label}");
    println!("==================================================");
    println!(
        "iterations: ledger={LEDGER_ITERS} keygen={KEYGEN_ITERS} sign={SIGN_ITERS} xt={XT_ITERS}"
    );

    // 3. Generate an account using the seed (deterministic keypair generation)

    let t0 = Instant::now();
    let signer = S::new(SEED32);
    println!("Keypair generated in {:?}", t0.elapsed());

    let sender = signer.account();
    let (pk_len, sig_len, pk_in_sig_len) = signer.sizes(b"keysize-check");
    print_slh_dsa_sizes(&label, pk_len, sig_len, pk_in_sig_len, &sender);
    println!("{label} account: {sender}");

    // 4. Funding the account with some coins

    println!("funding {label} account...");
    fund_account(ctx.api, ctx.alice, &sender, FUND_AMOUNT).await?;
    println!("funding {label} OK");

    free_balance(ctx.api, &format!("{label} account"), &sender).await?;

    // 5. Performance evaluation: Ledger Latency (submit -> in block -> finalized)

    println!("\n[1/4] Ledger latency ({LEDGER_ITERS} iterations)");
    measure_ledger_latency(
        ctx.api,
        &signer,
        &sender,
        ctx.alice_account,
        AMOUNT,
        LEDGER_ITERS,
        &format!("slh_{tag}_measure_transaction_latency.csv"),
    )
    .await?;

    // 6. Performance evaluation: Key generation from seed to key pair

    println!("\n[2/4] Key generation ({KEYGEN_ITERS} iterations)");
    measure_keygen_seed_to_keypair(
        &label,
        KEYGEN_ITERS,
        &format!("slh_{tag}_keygen.csv"),
        |i| {
            // a different seed every iteration (XOR the iteration counter into the first 4 bytes)
            let mut seed = SEED32;
            for (b, x) in seed.iter_mut().zip((i as u32).to_le_bytes()) {
                *b ^= x;
            }
            std::hint::black_box(S::new(seed));
            Ok(())
        },
    )?;

    // 7. Performance evaluation: pure signing latency (no network, no encoding, no submit)

    println!("\n[3/4] Pure signing latency ({SIGN_ITERS} iterations)");
    measure_pure_signing_time(
        &signer,
        &sender,
        SIGN_ITERS,
        &format!("slh_{tag}_sign_latency.csv"),
        &label,
    )?;

    // 8. Performance evaluation: extrinsic size and weight

    println!("\n[4/4] Extrinsic size and weight ({XT_ITERS} iterations)");
    measure_extrinsic_size_and_weight(
        ctx.api,
        ctx.rpc_client,
        &signer,
        &sender,
        ctx.alice_account,
        AMOUNT,
        &label,
        XT_ITERS,
        &format!("slh_{tag}_xt_size_weight.csv"),
    )
    .await?;

    println!("\n {label} finished");
    Ok(())
}
