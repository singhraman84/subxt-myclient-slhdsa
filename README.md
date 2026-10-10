# Subxt Client (for benchmarking)
This is a small Rust client built using Subxt to interact with a Substrate-based chain. The main goal of this project is to measure different aspects of transaction performance. The code is not optimised for a production environment. For example, all variants of the Post-Quantum hashing algorithm are compiled in the node simultaneously, and the client does not perform all validation and sanitisation. The code is purely developed for experimentation and benchmarking.

Contact: Raman Singh, Raman.Singh@ieee.org or Raman.Singh@uws.ac.uk

## ⚡ Quickstart
This repo is part of a four-component experiment. Component 1 is Polkadot-sdk, which is a modular blockchain development framework for building scalable, interoperable, and customizable Web3 networks powered by Substrate and Polkadot. I have modified this framework to add the SLH-DSA DSA. The second component is Polkadot-sdk-solochain-template. It is a starter template in the Polkadot SDK for building an independent, standalone blockchain (solochain) with customizable runtime logic, networking, and consensus features. I have added SLHDSA to the solochain template, which is available as a repo: Polkadot-sdk-solochain-template-slhdsa (https://github.com/singhraman84/polkadot-sdk-solochain-template-slhdsa). The solochain template is used to run the Blockchain node using the modified Polkadot-sdk. 
The third component is the Subxt library, which is a Rust library for interacting with Substrate- and Polkadot-based blockchains through type-safe APIs, enabling developers to query chain data and submit transactions programmatically. The signer of SLH-DSA is added in addition to Dilithium, ecdsa and sr25519. The repo is available at (https://github.com/singhraman84/subxt). Finally, the fourth component is a custom client written to use the modified Subxt library and can interact with the node created by the modified solochain template. The custom Subxt client can be found at (https://github.com/singhraman84/subxt-myclient-slhdsa). 

Subxt-myclient-slhdsa --------------> Subxt -------------> polkadot-sdk-solochain-template-slhdsa ------------> Polkadot-sdk-slhdsa

The following variants of SLH-DSA are integrated: sha2_128s, sha2_128f, sha2_192s, sha2_192f, sha2_256s, sha2_256f, shake_128s, shake_128f, shake_192s, shake_192f, shake_256s and shake_256f.


## Experiment Summary and How to Run

The main aim of the experiment is to investigate the usage of all 12 variants of SLH-DSA in the Substrate Blockchain. User accounts are created that can use available DSA algorithms, for example, SLH-DSA. Initially, these accounts are created with no balance, and an amount is transferred from Alice's account. After that, each user account transfers a nominal amount back to Alice. All these transactions are signed using relevant DSA algorithms. 

## How to Run
**Step 1: Run the Blockchain node using the modified Solochain node**
Clone the polkadot-sdk-solochain-template-slhdsa repo and run the commands:

- **Clone the repo:**
https://github.com/singhraman84/polkadot-sdk-solochain-template-slhdsa

There are two branches: the main branch uses the normal Substrate block generation mechanism and generates a block every 6 seconds. The slhdsa-instant branch is for benchmarking purposes. If you use this branch, the block generation will be instant, almost always one transaction per block. The block will be generated if there are any transactions or extrinsics to finalise. 

- **To use the instant block generation mode, switch to the "slhdsa-instant" branch:**
git switch slhdsa-instant

- **Build:**
cargo build --release

- **Run the node:**
./target/release/solochain-template-node --dev

There is no need to clone polkadot-sdk because the solochain-template will access the required dependency from GitHub directly. 

**Step 2: Explore the running node data using Polkadot.js.org**
Open a web browser and browse the website: https://polkadot.js.org/apps. Now configure the custom endpoint to 127.0.0.1:9944, which will read the local node's metadata and display all statistics, including blocks, inside the browser for easy viewing and navigation. 

- Navigate to the Polkadot/Substrate Portal in your web browser.
- Click the Network Selector dropdown in the top-left corner.
- Scroll down to the Development section.
- Select Local Node (ws://127.0.0.1:9944) and click Switch.

Also, because we have made changes in sp-core, we will need to tell the UI how to decode them:

- In the top navigation bar, go to Settings > Developer.
- Paste your Solochain’s custom JSON types (as given below) into the text area and click Save & Apply. Because of the size of signatures, there will be a problem in displaying transaction details on web browsers because of size limitation. 
  
```json
{
  "MultiSignature": {
    "_enum": {
      "Ed25519": "[u8;64]",
      "Sr25519": "[u8;64]",
      "Ecdsa": "[u8;65]",
      "Eth": "[u8;65]",
      "SlhDsaSha2128s": "SlhDsaSha2128sMultiSig",
      "SlhDsaSha2128f": "SlhDsaSha2128fMultiSig",
      "SlhDsaSha2192s": "SlhDsaSha2192sMultiSig",
      "SlhDsaSha2192f": "SlhDsaSha2192fMultiSig",
      "SlhDsaSha2256s": "SlhDsaSha2256sMultiSig",
      "SlhDsaSha2256f": "SlhDsaSha2256fMultiSig",
      "SlhDsaShake128s": "SlhDsaShake128sMultiSig",
      "SlhDsaShake128f": "SlhDsaShake128fMultiSig",
      "SlhDsaShake192s": "SlhDsaShake192sMultiSig",
      "SlhDsaShake192f": "SlhDsaShake192fMultiSig",
      "SlhDsaShake256s": "SlhDsaShake256sMultiSig",
      "SlhDsaShake256f": "SlhDsaShake256fMultiSig"
    }
  },
  "SlhDsaSha2128sMultiSig":  { "signature": "[u8;7856]",  "public": "[u8;32]" },
  "SlhDsaSha2128fMultiSig":  { "signature": "[u8;17088]", "public": "[u8;32]" },
  "SlhDsaSha2192sMultiSig":  { "signature": "[u8;16224]", "public": "[u8;48]" },
  "SlhDsaSha2192fMultiSig":  { "signature": "[u8;35664]", "public": "[u8;48]" },
  "SlhDsaSha2256sMultiSig":  { "signature": "[u8;29792]", "public": "[u8;64]" },
  "SlhDsaSha2256fMultiSig":  { "signature": "[u8;49856]", "public": "[u8;64]" },
  "SlhDsaShake128sMultiSig": { "signature": "[u8;7856]",  "public": "[u8;32]" },
  "SlhDsaShake128fMultiSig": { "signature": "[u8;17088]", "public": "[u8;32]" },
  "SlhDsaShake192sMultiSig": { "signature": "[u8;16224]", "public": "[u8;48]" },
  "SlhDsaShake192fMultiSig": { "signature": "[u8;35664]", "public": "[u8;48]" },
  "SlhDsaShake256sMultiSig": { "signature": "[u8;29792]", "public": "[u8;64]" },
  "SlhDsaShake256fMultiSig": { "signature": "[u8;49856]", "public": "[u8;64]" }
}
```


**Step 3: Run the experiments using the custom Subxt client**
Clone the Subxt-myclient-slhdsa repo and run the commands. There are two branches: the master branch is a normal branch that generates blocks as per standard Substrate configuration, like 6-second block finalisation. The other branch is slhdsa-instant, which generates blocks instantly. This instant block generation avoids network latency and other delays and is hence preferred for benchmarking. So, it is advised to run the node using the slhdsa-instant branch. 

This client can create accounts using a seed, submit balance transfer transactions, and measure various performance parameters like time to inclusion in a block, time to finalisation, signing time, extrinsic size and weight. This client also writes results to CSV for later analysis. The number of iterations for transactions, key generations, signing, extrinsic size, etc can be changed in the main.rs code as per the requirement.

- **Clone the repo:**
git clone https://github.com/singhraman84/subxt-myclient-slhdsa

Three files: solochain_metadata.scale, chain.rs and chain_readable.rs are running node-specific and should be replaced by newly created files for your specific running node.

- **Generate the running node-related metadata required to run the client**
Generate metadata (You should have subxt-cli installed):

_subxt metadata --url ws://127.0.0.1:9944 > solochain_metadata.scale_

- **Create the chain.rs and chain_readable.rs inside the /src folder. **

_subxt codegen --url ws://127.0.0.1:9944 > src/chain.rs_

_cp src/chain.rs src/chain_readable.rs_

_rustfmt src/chain_readable.rs_

- **Build:**
cargo build --release

- **Run the client:**
cargo run --release -- sha2-128s

The SLH-DSA varaint can be passed as CLI arguement as shown in the above command. All variants that can be passed as arguemnt and run are: sha2-128s, sha2-128f, sha2-192s, sha2-192f, sha2-256s, sha2-256f, shake-128s, shake-128f, shake-192s, shake-192f, shake-256s and shake-256f. The number of transactions, keygen, ledger, extrinsic etc can be changed in the main.rs and rebuild the project. 

This will use the modified subxt library (from my GitHub repo) and submit extrisnsics signed using ser25519, ECDSA, varaints of SLH-DSA and submit them to the running solochain. 

**Step 4: Explore the blocks and transactions in a web browser**
Again, visit the web browser that you configured in step 2. You should see the number of blocks generated, and on the right side, you will see a list of all transactions. Now, explore the transactions, specifically transfer-related ones, and note the account IDs which are associated with user accounts that used various DSAs, including SLH-DSA. 

**Step 5: Further Investigation: client: "subxt-myclient-blockstat"**
Another client is being developed to investigate the throughput and block sizes for a batch of transactions. A number of transactions, for example, 1000 transactions, can be submitted to a running node (with the master branch of polkadot-sdk-solochain-template-slhdsa. 
Repo of subxt-myclient-blockstat: https://github.com/singhraman84/subxt-myclient-blockstat

Build and run instructions are available on this repo. 

