# kal-sc

Smart contract SDK for the Kalvora Network. Write contracts in Rust, compile
to WebAssembly, and deploy to Kalvora validators.

`kal-sc` wraps the native host ABI exposed by Kalvora validators in a safe,
idiomatic Rust API. It handles serialization, memory management, and the
different execution contexts (direct calls, `delegatecall`, derived wallets,
etc.) so you can focus on contract logic.

Kalvora Network contract ID:

```text
KALXvxhUMJERCse4e6b2jeXFkcqqpiUByQQckvPZm4szmF3Ao
```

The same value is exported as `kal_sc::KALVORA_NETWORK_CONTRACT_ID`. IDs for
the other core network contracts are exported alongside it:

| Constant                      | Contract        |
|-------------------------------|-----------------|
| `KALVORA_NETWORK_CONTRACT_ID` | KAL             |
| `PREGOV_CONTRACT_ID`          | PreGov          |
| `KIP_CONTRACT_ID`             | Kip             |
| `LEGAL_CONTRACT_ID`           | Legal           |
| `MINT_CONTRACT_ID`            | Mint            |
| `TREASURY_CONTRACT_ID`        | Treasury        |
| `TECH_CONTRACT_ID`            | Tech            |
| `MARKETING_CONTRACT_ID`       | Marketing       |
| `BRIDGE_TOKENS_CONTRACT_ID`   | BridgeTokens    |
| `BRIDGE_GUARDIANS_CONTRACT_ID`| BridgeGuardians |
| `SMART_CONTRACT_MAINTENANCE_CONTRACT_ID` | Smart Contract Maintenance |
| `CIRCULATING_SUPPLY_CONTRACT_ID` | CirculatingSupply |
| `DEX_CONTRACT_ID`             | DEX             |
| `KPI_CONTRACT_ID`             | KPI             |
| `NETWORK_FEE_CONTRACT_ID`     | NetworkFee      |
| `STAKING_CONTRACT_ID`         | Staking         |
| `EMERGENCY_CONTRACT_ID`       | Emergency       |
| `ALGOPOLICY_CONTRACT_ID`      | AlgoPolicy      |

The Treasury wallet address is exported as `TREASURY_WALLET`.

## Installation

```toml
[dependencies]
kal-sc = "0.1"
```

You will also need the WASM target:

```bash
rustup target add wasm32-unknown-unknown
```

## Validator compatibility

Version 0.1.3 requires a validator that exposes `native_functions_v2`.
Output-producing operations run once and return their exact result length.
The SDK checks the length, allocates initialized storage, and consumes the
pending bytes with `output_copy`; it never retries the operation to size a
buffer. Each result is limited to 16 MiB, and the validator also limits total
pending output across nested calls.

Validators retain the original `native_functions` imports for existing Wasm
contracts. Rebuild contracts with this SDK to use the owned output protocol;
there is no fallback to the original output ABI. Nested `call` and
`delegatecall` arguments and results use counted, length-prefixed UTF-8 strings,
so empty values and `##`, `[res]`, or `[end]` inside a string remain literal.
The encoded parameter vector is limited to 65,536 bytes.

### Multi-PQC & Multisig verification (`crypto`)

`kal-sc` exposes `crypto::{KeyAlgorithm, MultisigWitness, encode_multisig_witnesses, verify_signature_v2, verify_multisig}` (with `KeyAlgorithm` and `MultisigWitness` also re-exported at the crate root) backed by `native_functions_v2`:

- `KeyAlgorithm` covers all 9 PQC schemes (`1..=9`): `FnDsa512`, `FnDsa1024`, `MlDsa44`, `MlDsa65`, `MlDsa87`, `SlhDsaSha2_128s`, `SlhDsaSha2_192s`, `SlhDsaSha2_128f`, `SlhDsaSha2_256s`.
- `verify_signature_v2(address, algorithm, message, signature)` takes **raw** `message` bytes (not hex), accepts either exact raw signature bytes or exact ASCII hex (`2 * algorithm.signature_len()`), and returns `false` if the algorithm is retired via `retired_algos` or the wallet/slot is missing. **Validator quirk:** `address` is treated as raw bytes *only* when `address.len() == 32`; wider canonical raw addresses (`64/128/256/512/1126` bytes) must be passed Base58-encoded.
- `verify_multisig(address, message, witnesses_payload)` takes canonical raw (`32/64/128/256/512` bytes, or `1126` with the low 7 bits (`0x7f`) of the last byte cleared — last byte `0x00` or `0x80`) or UTF-8 Base58 `address`, **raw** `message` bytes, and a payload framed by `encode_multisig_witnesses`. Witnesses must contain **raw binary signatures only** (no hex), be ordered **strictly ascending** by decoded raw member address with no duplicates, obey `retired_algos`, and stay within `MAX_MULTISIG_WITNESSES` (`128`), `MAX_MULTISIG_CPU_WEIGHT` (`128`), and `MAX_MULTISIG_AUTH_BYTES` (`512 KiB`).

### Contract fee-limit wrappers

Fee-bearing sends from contract-owned wallets require an explicit contract fee cap via the `*_with_fee_limit` wrappers (legacy `send*` and `txn::coin` remain fee-free-only for contract wallets and reject fee-bearing transfers with `Contract fee not authorized`):

- `transfer::send_with_fee_limit(token, amount, to, sender, fee_asset, max_fee)`
- `transfer::send_multi_with_fee_limit(token, input_amount, amounts, to, sender, fee_asset, max_fee)`
- `transfer::send_all_with_fee_limit(to, sender, fee_asset, max_fee)` (cumulative `max_fee` across all attempted sweep children)
- `transfer::burn_with_fee_limit(token, amount, sender, fee_asset, max_fee)`
- `txn::coin_with_fee_limit(txn, sender, fee_asset, max_fee)` (wraps `submit_txn_with_fee_limit`)

`fee_asset` is the expected fee asset contract ID and `max_fee` is the maximum contract fee in that asset's raw units (`uint256` decimal string); invalid values trap execution. For `Sender::Caller` there is no `*_with_fee_limit` host import, so the `transfer::*_with_fee_limit` helpers delegate to `transfer` / `transfer_multi` / `transfer_all` and remain governed by the caller's signed per-execution allowance checks.

### Breaking Postcard wire changes (crate version remains `0.1.3`)

Rebuild contracts targeting updated validators; `Cargo.toml` remains at version `0.1.3` for now:

- `PublicKey` is now a 1-based Postcard enum: `1 = Wallet(String)`, `2 = Governance(String)`, `3 = SmartContract(String)`, `4 = ParentContract(String)`. Discriminant `0` and values `>= 5` are rejected.
- `GovernanceType::Granular = 5` and `Governance.voting_ratio: Vec<VotingInstrumentRatio>` were added (`fast_quorum` remains as a deprecated positional slot).
- `InstrumentContractTXN.vanity_nonce: u64` was appended (defaults to `0`).

## Hello contract

```rust
use kal_sc::{emit, wasmedge_bindgen};

#[wasmedge_bindgen]
pub fn init() {
    emit("contract initialized");
}

#[wasmedge_bindgen]
pub fn hello(name: String) {
    emit(&format!("hello, {}", name));
}
```

Build with:

```bash
cargo build --target wasm32-unknown-unknown --release
```

The resulting `.wasm` in `target/wasm32-unknown-unknown/release/` is what you
deploy to the Kalvora Network.

> **Note:** `kal-sc` only works inside a Kalvora validator. On non-WASM
> targets every host function is stubbed to panic with a clear message, so the
> crate compiles (and docs build) everywhere, but contract logic can only be
> exercised on-chain.

## Module overview

| Module       | Purpose                                                                   |
|--------------|---------------------------------------------------------------------------|
| `transfer`   | Move tokens: `send`, `send_multi`, `send_all`, `deposit`, `burn`, `mint`, and `*_with_fee_limit` variants. |
| `state`      | Persist data: `save`, `load`, `clear`, `exists`, scoped by `Target`.      |
| `query`      | Read network state: balances, token metadata, contract existence, etc.    |
| `call`       | Invoke other contracts: `execute` (context-switch) or `delegate`.         |
| `txn`        | Submit raw network transactions (`CoinTXN`, `MintTXN`, contract create, `coin_with_fee_limit`). |
| `wallet`     | Derive wallets owned by this contract (`derive`, `derive_delegate`, …).   |
| `context`    | Read the current frame: sender, block time, contract identity, etc.      |
| `crypto`     | Hashing (`sha256`, `sha512`, `blake3`, `shake`) and PQC/multisig verification (`verify_signature_v2`, `verify_multisig`). |

Top-level helpers:

- `emit(msg)` / `emit_block(msg)` — log messages from the contract.
- `encode(&value)` / `decode(&s)` — round-trip any `Serialize` type through
  `postcard + base64`, useful for packing structured data into a single
  parameter string.

Full API docs: [docs.rs/kal-sc](https://docs.rs/kal-sc).

## The `Sender` enum

The most important concept in `kal-sc` is the [`transfer::Sender`] enum. It
tells the host *which wallet* an operation should act through. Pick the wrong
variant and your transfer will move funds from the wrong place (or be rejected).

| Variant                      | Wallet used                                                                         |
|------------------------------|-------------------------------------------------------------------------------------|
| `Sender::Caller`             | The user who signed the outer transaction.                                          |
| `Sender::Sc`                 | This contract's wallet (the originally-called contract).                            |
| `Sender::Current`            | The wallet of the currently-executing contract in a `delegatecall` chain.           |
| `Sender::Delegate { ... }`   | A different contract's wallet, resolved from `(name, instance)`.                    |
| `Sender::Derived { seed }`   | A wallet derived from this contract via `wallet::derive`.                           |
| `Sender::DerivedCurrent`     | A wallet derived from the currently-executing contract via `wallet::derive_current`.|
| `Sender::DerivedDelegate`    | A wallet derived from a different contract via `wallet::derive_delegate`.           |

In a contract called directly (no `delegatecall`), `Sc` and `Current` are the
same wallet. They only diverge once one contract delegatecalls into another.

## Example — token operations

```rust
use kal_sc::transfer::{self, Sender};
use kal_sc::{emit, wasmedge_bindgen};

#[wasmedge_bindgen]
pub fn payout(token: String, amount: String, to: String) {
    // Pay out from the caller's wallet (requires their signature).
    let ok = transfer::send(&token, &amount, &to, &Sender::Caller);
    emit(&format!("payout ok={}", ok));
}

#[wasmedge_bindgen]
pub fn fund_self(token: String, amount: String) {
    // Move tokens from the caller into this contract's wallet.
    let ok = transfer::deposit(&token, &amount, &Sender::Sc);
    emit(&format!("fund ok={}", ok));
}
```

## Example — state

```rust
use serde::{Deserialize, Serialize};
use kal_sc::state::{self, Target};
use kal_sc::{emit, wasmedge_bindgen};

#[derive(Serialize, Deserialize, Default)]
struct Profile {
    name: String,
    score: u64,
}

#[wasmedge_bindgen]
pub fn set_profile(name: String, score: String) {
    let p = Profile { name, score: score.parse().unwrap_or(0) };
    state::save("PROFILE", &p, &Target::This);
}

#[wasmedge_bindgen]
pub fn get_profile() {
    let p: Profile = state::load("PROFILE", &Target::This).unwrap_or_default();
    emit(&format!("{}:{}", p.name, p.score));
}
```

## Example — proxy / `delegatecall`

A common pattern: a small **proxy** contract that `delegatecall`s into a larger
**logic** contract, allowing the logic to be swapped without migrating user
state.

```rust
use kal_sc::{call, emit, wasmedge_bindgen};

#[wasmedge_bindgen]
pub fn execute(function: String, parameters: String) {
    let params: Vec<String> = if parameters.is_empty() {
        vec![]
    } else {
        parameters.split(',').map(String::from).collect()
    };
    let results = call::delegate("my_logic", "1", &function, &params);
    for r in results {
        emit(&r);
    }
}
```

In this setup, inside `my_logic`:

- `Sender::Sc` and `Sender::Caller` refer to the proxy / outer caller.
- `Sender::Current` refers to `my_logic`'s own wallet.

## Creating contracts and minting

Token and NFT contracts can be created from inside another contract via
`txn::contract`. To mint into a contract you own, you must register the minting
authority as a `RestrictedKey` at creation time:

```rust
use kal_sc::txn;
use kal_sc::{
    CoinDenomination, InstrumentContractTXN, PublicKey, RestrictedKey, TxnSender,
};

let minter = RestrictedKey {
    public_key: PublicKey::sc("my_logic", Some("1")),
    mint: true,
    update_contract: true,
    key_weight: 1,
    ..Default::default()
};

let new_contract = InstrumentContractTXN {
    contract_id: "$MINE+0001".to_string(),
    contract_version: 1,
    symbol: "MINE".to_string(),
    name: "My Token".to_string(),
    restricted_keys: vec![minter],
    max_supply: Some("1000000000000".to_string()),
    coin_denomination: Some(CoinDenomination {
        denomination_name: "parts".to_string(),
        amount: "1".to_string(),
    }),
    ..Default::default()
};

txn::contract(&new_contract, TxnSender::Current);
```

`PublicKey::sc(name, instance)` returns
`PublicKey::SmartContract("sc_<name>_<instance>")`, which is the format the
network uses to identify a smart contract as a restricted-key holder.

## Targets and builds

`kal-sc` is designed for `wasm32-unknown-unknown` only. Host functions are
stubbed to panic when compiled for other targets, so the crate builds on any
target but calling any host-backed function off-chain will panic.

Recommended release build:

```bash
cargo build --target wasm32-unknown-unknown --release
```

For a smaller output, add to the consuming crate's `Cargo.toml`:

```toml
[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
strip = true
```

## MSRV

Rust 1.70 or newer.

## Further reading

- Full API reference: [docs.rs/kal-sc](https://docs.rs/kal-sc)
- Source repository: [github.com/w-tw/kal-sc-rust](https://github.com/w-tw/kal-sc-rust)

## License

Licensed under the Apache License, Version 2.0 ([LICENSE](LICENSE) or
<https://www.apache.org/licenses/LICENSE-2.0>).

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in this crate shall be licensed as Apache-2.0, without any
additional terms or conditions.
