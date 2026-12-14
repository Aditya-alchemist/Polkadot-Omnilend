# OmniLend

**A lending-focused parachain built with the Polkadot SDK and FRAME.**

OmniLend is an experimental standalone parachain designed to provide the foundation for an on-chain lending protocol. It is built using the Polkadot SDK, Cumulus, and custom FRAME pallets.

The long-term goal is to support a lending environment where users can supply assets, use collateral, borrow against their positions, and manage liquidation through native runtime logic.

The project is currently under active development. Its initial implementation focuses on the parachain runtime, asset infrastructure, and the first lending pallet.

---

## Overview

OmniLend is designed around three main components:

- **Parachain runtime:** Defines the chain's execution environment and composes the FRAME pallets.
- **Lending pallet:** Implements the initial lending-related storage and dispatchable operations.
- **Asset infrastructure:** Uses the native FRAME Assets pallet to provide on-chain asset functionality.

The project uses the Polkadot SDK's Cumulus framework to build a parachain that can connect to a relay chain.

### Current implementation

| Component | Status |
|---|---|
| Custom parachain runtime | Implemented |
| Cumulus parachain infrastructure | Configured |
| Custom OmniLend lending pallet | Initial implementation |
| Supply extrinsic | Implemented |
| Supply accounting storage | Implemented |
| Supply events and validation | Implemented |
| FRAME Assets pallet | Integrated into runtime |
| Development chain specification | Available |
| Local relay chain configuration | Available |
| Borrowing and collateral management | Planned |
| Liquidation mechanism | Planned |
| Actual asset transfers in lending operations | Planned |

**Note:** The current `supply()` implementation records an account's supplied amount in runtime storage. It does not yet transfer or lock assets through the Assets pallet.

---

## Architecture

OmniLend follows the modular architecture of a Polkadot SDK-based parachain.

```text
                    OmniLend Parachain
                            |
             +--------------+--------------+
             |                             |
        Parachain Node                Runtime
             |                             |
      Block Production             FRAME Pallets
             |                             |
      Cumulus Framework       +-------------+-------------+
             |               |             |             |
       Relay Chain       Balances      Assets       OmniLend
             |                                         Lending
       Rococo Local                                  Pallet
```

### Repository structure

```text
Polkadot-OmniLend/
│
├── node/
│   ├── src/
│   │   ├── chain_spec.rs
│   │   ├── cli.rs
│   │   ├── command.rs
│   │   ├── rpc.rs
│   │   ├── service.rs
│   │   └── main.rs
│   └── Cargo.toml
│
├── pallets/
│   ├── omnilend-lending/
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── mock.rs
│   │   │   └── tests.rs
│   │   └── Cargo.toml
│   │
│   └── template/
│
├── runtime/
│   └── src/
│       ├── configs/
│       ├── apis.rs
│       ├── genesis_config_presets.rs
│       └── lib.rs
│
├── .github/
├── Cargo.toml
├── Cargo.lock
├── Dockerfile
├── dev_chain_spec.json
├── zombienet.toml
└── zombienet-omni-node.toml
```

### 1. Runtime

The runtime is the core execution environment of OmniLend.

It is built using FRAME and Cumulus and composes the following pallets:

| Pallet | Purpose |
|---|---|
| System | Core blockchain functionality |
| ParachainSystem | Parachain integration with the relay chain |
| Balances | Native account balances |
| TransactionPayment | Transaction fee handling |
| Sudo | Development root administration |
| CollatorSelection | Collator management |
| Session | Session key management |
| Aura | Block authoring |
| XcmpQueue | Cross-chain message queue |
| PolkadotXcm | XCM functionality |
| MessageQueue | Message processing |
| TemplatePallet | Retained FRAME template pallet |
| OmniLend | Custom lending logic |
| Assets | Multi-asset functionality |

The runtime currently uses:

- `u128` as its balance type.
- `u32` as its block number type.
- Aura-based block production.
- A parachain ID of `1000`.
- A configured average block time of 6 seconds.

The runtime also includes XCM and XCMP infrastructure. Application-level cross-chain lending functionality is not yet implemented.

### 2. OmniLend Lending Pallet

Location: `pallets/omnilend-lending/`

The custom lending pallet is being developed independently from the original template pallet.

It currently provides the initial supply-accounting functionality.

#### Storage

The pallet defines:

```rust
pub type Supplied<T: Config> =
    StorageMap<
        _,
        Blake2_128Concat,
        T::AccountId,
        u128,
        ValueQuery
    >;
```

This storage map tracks the total amount recorded as supplied by each account.

#### Dispatchable functions

**`supply(origin, amount)`**

Allows a signed account to record a supply amount.

The operation:

1. Verifies that the caller is signed.
2. Rejects zero amounts.
3. Uses checked arithmetic to prevent overflow.
4. Updates the account's supplied balance.
5. Emits a successful supply event.

Example:

```rust
OmniLend::supply(
    RuntimeOrigin::signed(alice),
    1_000
);
```

#### Events

```rust
SuppliedSuccessfully {
    who: T::AccountId,
    amount: u128,
}
```

#### Errors

| Error | Description |
|---|---|
| `ZeroAmount` | The supplied amount must be greater than zero. |
| `BalanceOverflow` | The resulting supplied amount would exceed the `u128` limit. |

#### Testing

The pallet includes FRAME mock-runtime tests covering:

- Successful supply operations.
- Accumulation across multiple supply operations.
- Rejection of zero-value supplies.
- Overflow protection.

The tests validate the pallet's accounting logic. They do not yet test real asset transfers.

### 3. Asset Infrastructure

OmniLend integrates the native `pallet-assets` implementation into its runtime.

The Assets pallet is configured with:

- `u128` asset balances.
- `Balances` as its currency.
- Signed account authorization for asset creation.
- Root authorization for force operations.

The development genesis configuration also initializes a test asset:

| Property | Value |
|---|---|
| Asset ID | `1` |
| Name | Test USD |
| Symbol | TUSD |
| Decimals | `6` |

This provides a starting point for integrating asset-backed lending operations.

---

## Technology Stack

| Technology | Usage |
|---|---|
| Rust | Primary programming language |
| Polkadot SDK | Blockchain development framework |
| FRAME | Runtime and pallet development |
| Cumulus | Parachain infrastructure |
| Substrate | Blockchain runtime foundations |
| Aura | Block production |
| XCM / XCMP | Cross-chain infrastructure |
| `pallet-assets` | Multi-asset management |
| Zombienet | Local relay chain and parachain testing |
| Cargo | Dependency and build management |

The project currently uses Polkadot SDK version `2611.0.0`.

---

## Getting Started

### Prerequisites

Install the following tools:

- Rust and Cargo
- Polkadot SDK-compatible Rust components
- Git
- Zombienet
- Polkadot relay-chain binaries
- `polkadot-omni-node` if using the Omni Node configuration

The project has been developed using Rust 1.88.0.

Install the WebAssembly target:

```bash
rustup target add wasm32-unknown-unknown
```

Install the Rust source component:

```bash
rustup component add rust-src
```

### Clone the repository

```bash
git clone https://github.com/Aditya-alchemist/Polkadot-OmniLend.git

cd Polkadot-OmniLend
```

### Build the project

Build the workspace:

```bash
cargo build --workspace --locked
```

Build the runtime using the production profile:

```bash
cargo build --profile production --locked \
    --package parachain-template-runtime
```

### Run tests

Run the workspace test suite:

```bash
cargo test --locked
```

Run the lending pallet tests independently:

```bash
cargo test --locked -p pallet-omnilend-lending
```

---

## Running a Local Parachain

OmniLend includes a development chain specification and Zombienet configuration.

The local network consists of:

- Two relay-chain validators: Alice and Bob.
- One parachain collator: Charlie.
- Parachain ID: `1000`.
- Relay chain: `rococo-local`.

### Option 1: Run with Omni Node

Install the Omni Node binary:

```bash
cargo install polkadot-omni-node
```

Build the runtime:

```bash
cargo build --profile production --locked \
    --package parachain-template-runtime
```

The repository includes a development chain specification at:

```text
dev_chain_spec.json
```

Start the local parachain using the supplied configuration:

```bash
zombienet --provider native spawn zombienet-omni-node.toml
```

The configuration expects:

- `polkadot` to be available on your PATH.
- `polkadot-omni-node` to be available on your PATH.
- The development chain specification to be accessible at `./dev_chain_spec.json`.

### Option 2: Run with the custom parachain node

The repository also contains a custom parachain node implementation.

Build the workspace, including the node:

```bash
cargo build --workspace --locked
```

Start the local network:

```bash
zombienet --provider native spawn zombienet.toml
```

This configuration expects the `parachain-template-node` binary to be available on your PATH.

The node is an alternative to Omni Node and uses the same runtime.

---

## Development and Testing

OmniLend is being developed incrementally.

The current development focus is on building the runtime and implementing protocol functionality as independent FRAME pallets.

Suggested development workflow:

1. Implement or modify a pallet.
2. Add the pallet to the runtime.
3. Configure its runtime dependencies.
4. Write mock-runtime unit tests.
5. Run the pallet tests.
6. Build the runtime.
7. Test the integrated runtime on a local development network.

For runtime-focused experimentation, the Polkadot SDK template also supports development with Chopsticks.

---

## Roadmap

The following are planned development milestones, not claims of existing functionality.

### Phase 1 — Parachain Foundation

- [x] Set up a Polkadot SDK parachain workspace.
- [x] Configure the custom runtime.
- [x] Integrate the OmniLend lending pallet.
- [x] Integrate the FRAME Assets pallet.
- [x] Implement initial supply accounting.
- [x] Add validation and unit tests.
- [ ] Complete lending-to-assets integration.

### Phase 2 — Lending Core

- [ ] Implement asset-backed deposits.
- [ ] Implement collateral accounting.
- [ ] Define collateral factors and borrowing limits.
- [ ] Implement borrowing operations.
- [ ] Implement repayment operations.
- [ ] Add position and debt tracking.

### Phase 3 — Risk Management

- [ ] Implement collateral valuation.
- [ ] Integrate price oracles.
- [ ] Implement health-factor calculations.
- [ ] Implement liquidation eligibility checks.
- [ ] Implement liquidation execution and penalties.

### Phase 4 — Cross-Chain Functionality

- [ ] Integrate XCM-based asset transfers.
- [ ] Explore cross-chain collateral management.
- [ ] Support interactions with other parachains.
- [ ] Evaluate additional security and risk controls.

### Phase 5 — Testing and Deployment

- [ ] Expand unit and integration test coverage.
- [ ] Add benchmarking for custom pallets.
- [ ] Conduct security reviews.
- [ ] Prepare a public testnet.
- [ ] Evaluate production deployment requirements.

---

## Contributing

Contributions, suggestions, and discussions are welcome.

If you are interested in contributing:

1. Fork the repository.
2. Create a feature branch.
3. Make your changes.
4. Add or update tests.
5. Submit a pull request with a clear description of the changes.

Please keep pallet logic modular and include tests for new runtime functionality.

---

## License

This project currently includes an `Unlicense` license file.

See [LICENSE](LICENSE) for the full license text.

---

## Author

**Aditya Kumar Mishra**

- GitHub: [@Aditya-alchemist](https://github.com/Aditya-alchemist)
- Repository: [Polkadot-OmniLend](https://github.com/Aditya-alchemist/Polkadot-OmniLend)

---

*OmniLend is an experimental blockchain development project. It is not a production-ready lending protocol. Do not use it to manage real assets or funds.*
