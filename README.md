# GitMoon on Stellar — composable Soroban contracts

[![ci](https://github.com/kuboprotocol/gitmoon-contracts/actions/workflows/ci.yml/badge.svg)](https://github.com/kuboprotocol/gitmoon-contracts/actions/workflows/ci.yml)

**GitMoon** is a code-hosting platform. This repository holds its on-chain layer on Stellar:
three Soroban contracts that call each other, deployed and wired with
[Caatinga](https://caatinga.xyz) (`ctg`).

Built for the **Caatinga Bounties — Multi-Contract & Composable DeFi** track.

| Contract | What it does | Calls |
|---|---|---|
| `registry` | Maps a GitMoon repository slug (`owner/name`) to its maintainer. Register, transfer (both parties sign), public reads, and `assert_maintainer` for other contracts. | — |
| `releases` | The maintainer publishes the SHA-256 of each release under a version. Versions are immutable. Anyone can `verify` a download against the on-chain hash. | `registry.assert_maintainer` |
| `rewards` | A USDC pool per repository. Anyone funds it; only the maintainer pays a contributor, and only for a version that was really published. Emits events. | `registry.is_registered`, `registry.assert_maintainer`, `releases.is_published`, USDC SAC `transfer` |

## Architecture

```
                 ┌───────────────────────────┐
                 │         registry          │   repo -> maintainer
                 └─────────────▲─────────────┘
          assert_maintainer    │     assert_maintainer / is_registered
             ┌─────────────────┴───────────────────┐
 ┌───────────┴───────────┐  is_published  ┌────────┴──────────────┐      ┌─────────────┐
 │       releases        │◄───────────────┤        rewards        ├─────►│ USDC (SAC)  │
 │ repo@version -> hash  │                │ repo -> USDC pool     │ xfer └─────────────┘
 └───────────────────────┘                └───────────────────────┘

 deploy order (Caatinga dependsOn):  registry ──► releases ──► rewards
```

A payout touches all three contracts in one transaction:

```
rewards.pay(maintainer, repo, contributor, amount, version)
  ├─ maintainer.require_auth()
  ├─ registry.assert_maintainer(repo, maintainer)   # permission + nested require_auth
  ├─ releases.is_published(repo, version)            # payout tied to a shipped release
  ├─ debit pool (checks-effects-interactions, lock)
  └─ usdc.transfer(rewards -> contributor, amount)
```

More detail: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).
Composability risks (dependency upgrades, reentrancy, auth replay, TTL):
[docs/COMPOSABILITY-RISKS.md](docs/COMPOSABILITY-RISKS.md).

## Repository layout

```
Cargo.toml                 Cargo workspace (soroban-sdk 30)
contracts/registry/        registry contract + tests
contracts/releases/        releases contract + tests (uses registry)
contracts/rewards/         rewards contract + tests (uses registry, releases, a SAC token)
caatinga.config.ts         deploy graph, constructor wiring, ctg wire checks, smoke reads
caatinga.artifacts.json    deployed contract IDs per network (written by ctg deploy)
scripts/demo-testnet.sh    end-to-end cross-contract demo with ctg invoke / ctg read
.github/workflows/ci.yml        cargo test + stellar contract build on every push
.github/workflows/testnet.yml   clean, reproducible testnet deploy with Caatinga
docs/                      architecture, composability risks, testnet run outputs
```

## Requirements

* Rust (stable, 1.91+) with `rustup target add wasm32v1-none`
* [Stellar CLI](https://github.com/stellar/stellar-cli) 23+ (CI uses 30.0.1)
* Node.js 22+ (for Caatinga, pinned at `@caatinga/cli` 3.14.1)

## Build and test

```bash
cargo test --workspace          # unit + cross-contract tests (registry + releases + rewards + test USDC)
stellar contract build          # or: npx ctg build
ls target/wasm32v1-none/release/*.wasm
```

What the tests cover (25 tests):

* **Cross-contract authorization**: the exact signed tree
  `releases.publish -> registry.assert_maintainer` and `rewards.pay -> registry.assert_maintainer`
  is asserted with `env.auths()`; a signature that omits the nested registry call is rejected;
  a non-maintainer is rejected by the registry even with every signature mocked.
* **Full flow** with a Stellar Asset Contract standing in for USDC: register → publish → fund →
  pay, balances on the token and in the pool, totals per repo and per contributor, events.
* **Propagation**: a maintainer transfer in `registry` immediately moves publish and payout rights
  in the other two contracts.
* Edge cases: duplicate repos and versions, empty slug/version, overdraw, zero/negative amounts,
  unregistered repo, unpublished version, pools isolated per repo, failed token pull credits
  nothing, admin-only upgrade.

## Deploy to testnet with Caatinga

```bash
npm install                                         # installs @caatinga/cli + @caatinga/core
stellar keys generate deployer --network testnet --fund
npx ctg doctor --network testnet --source deployer
npx ctg build                                       # one stellar contract build for the workspace
npx ctg deploy --network testnet --source deployer -y   # full graph: registry -> releases -> rewards
npx ctg wire   --network testnet --source deployer -y   # on-chain checks of the wiring
npx ctg status --network testnet
SOURCE=deployer bash scripts/demo-testnet.sh        # register -> publish -> verify -> pay (cross-contract)
```

`ctg deploy` resolves `${source.address}` and `${contracts.<name>.contractId}` in
`caatinga.config.ts`, deploys in dependency order, passes the IDs to each constructor and writes
them to `caatinga.artifacts.json`. No contract ID is copied by hand. `ctg wire` then asks
`releases` and `rewards` which registry / releases / token they were wired to and fails if the
answer differs from the artifacts.

The reward token defaults to Circle's testnet USDC SAC
(`CBIELTK6YBZJU5UP2WWQEUCYKLPU6AUNZ2BQ4WWFEIE3USCIHMXQDAMA`). Set `GITMOON_REWARD_TOKEN` to use any
other SEP-41 token.

The same procedure runs in GitHub Actions (**Actions → testnet deploy (Caatinga) → Run workflow**)
with a throw-away identity funded by friendbot and no secrets. Its outputs are committed under
[`docs/testnet/`](docs/testnet/).

## Testnet deployment

TESTNET_SECTION

## Caatinga friction log

FRICTION_SECTION

## License

MIT
