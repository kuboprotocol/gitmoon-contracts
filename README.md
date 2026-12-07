# GitMoon on Stellar — composable Soroban contracts

[![ci](https://github.com/kuboprotocol/gitmoon-contracts/actions/workflows/ci.yml/badge.svg)](https://github.com/kuboprotocol/gitmoon-contracts/actions/workflows/ci.yml)

**GitMoon** is a code-hosting platform. This repository holds its on-chain layer on Stellar:
three Soroban contracts that call each other, deployed and wired with
[Caatinga](https://caatinga.xyz) (`ctg`).

Built for the **Caatinga Bounties — Multi-Contract & Composable DeFi** track.

**Demo video** (2:54, English voiceover + captions): [docs/demo/gitmoon-caatinga-demo-voice.mp4](docs/demo/gitmoon-caatinga-demo-voice.mp4) (silent captions-only cut: [gitmoon-caatinga-demo.mp4](docs/demo/gitmoon-caatinga-demo.mp4)) —
architecture, `cargo test` (24/24), `ctg deploy` / `ctg wire` / `ctg status`, and the testnet run
register → publish → verify → rejected payout on an empty pool → fund 5 USDC → pay 2 USDC, with the
stellar.expert transactions. Every terminal line in the video comes from [`docs/testnet/`](docs/testnet/) or the CI logs.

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

What the tests cover (24 tests: registry 7, releases 6, rewards 11):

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
SOURCE=deployer bash scripts/demo-testnet.sh        # register -> publish -> verify -> fund/pay real testnet USDC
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

Deployed by the **testnet deploy (Caatinga)** workflow
([run 47938849917](https://github.com/kuboprotocol/gitmoon-contracts/actions/runs/47938849917)):
clean deploy, fresh friendbot identity, `ctg deploy` → `ctg wire` → `ctg status` → demo.
Full outputs: [`docs/testnet/`](docs/testnet/). Source of truth: [`caatinga.artifacts.json`](caatinga.artifacts.json).

| Contract | Testnet contract ID | WASM hash (sha256) |
|---|---|---|
| registry | [`CDSHOOH3QMRVZ4EWZE3JLLKU6JBPLUME7HWYHZJUIELVIM4FAWZAXGRI`](https://stellar.expert/explorer/testnet/contract/CDSHOOH3QMRVZ4EWZE3JLLKU6JBPLUME7HWYHZJUIELVIM4FAWZAXGRI) | `6f7fce723bc2277b33f180eb01b441c666e3bd18de7b9e603a2b03418ef3e76a` |
| releases | [`CBHBMDOD6G7RSNDDPU4SMKWLAF37NVJYL6HHX7VT4AEQHM3ESECINODV`](https://stellar.expert/explorer/testnet/contract/CBHBMDOD6G7RSNDDPU4SMKWLAF37NVJYL6HHX7VT4AEQHM3ESECINODV) | `2bb4f145966e65d6ff996d3f77a1f40b34dfb36657d513e365ffec4d87702a99` |
| rewards | [`CC47WOSPCNR76YYUMSHLXI3MJOB2MRRP43FK5Q4GQSOY3QAO2GF3YU62`](https://stellar.expert/explorer/testnet/contract/CC47WOSPCNR76YYUMSHLXI3MJOB2MRRP43FK5Q4GQSOY3QAO2GF3YU62) | `29504568da68019d02aa28b8119e329cd34945e5fd682818be50c1ed5f464b5f` |
| reward token | USDC SAC `CBIELTK6YBZJU5UP2WWQEUCYKLPU6AUNZ2BQ4WWFEIE3USCIHMXQDAMA` | — |

`ctg status --network testnet`:

```
CONTRACT  CONTRACT ID  WASM HASH  DEPLOYED  BINDINGS  DEPS
────────  ───────────  ─────────  ────────  ────────  ──────────────────
registry  CDSHO…XGRI   6f7fce72   ✓         fresh     —
releases  CBHBM…NODV   2bb4f145   ✓         fresh     registry
rewards   CC47W…YU62   29504568   ✓         fresh     registry, releases
```

Demo transactions (all on testnet, from `scripts/demo-testnet.sh`):

| Step | Cross-contract path | Transaction |
|---|---|---|
| `registry.register` | — | [2066993b…](https://stellar.expert/explorer/testnet/tx/2066993bc5e0d594accea5407fe75e720c207520005aa4a49afeed9a10a2c27f) |
| `releases.publish` v0.1.0 (hash = rewards WASM) | releases → registry.assert_maintainer | [4342bb2c…](https://stellar.expert/explorer/testnet/tx/4342bb2c75b6ee19fcaa1d69e00fa3b071eb939ce95059e8a47b965ef4c17e9b) |
| `rewards.pay` from an empty pool | rewards → registry → releases → `Error(Contract, #3)` InsufficientBalance (simulated, rejected) | — |
| `rewards.fund` 5 USDC | rewards → registry.is_registered → USDC.transfer | [160d8ac2…](https://stellar.expert/explorer/testnet/tx/160d8ac2f2857d4503e50de83d67de0ff13537a3149cecda862e6a27a6161563) |
| `rewards.pay` 2 USDC to a contributor | rewards → registry.assert_maintainer → releases.is_published → USDC.transfer | [2e00acea…](https://stellar.expert/explorer/testnet/tx/2e00acea439caadd81316c860af7743ad1775cd18ef256dfd9e69fb868b2329b) |

After the run: pool balance 3 USDC, contributor earned 2 USDC (`rewards.earned`), contributor's
USDC balance 2 USDC. Testnet USDC was bought on the testnet SDEX with friendbot XLM, so the whole
run needs no faucet and no secrets.

The deployer key lives only inside the CI runner and is discarded, so these testnet instances have
no reachable admin (no upgrades). Deploy with your own identity if you need `ctg upgrade`.

## Caatinga friction log

Notes from building and deploying this project with `@caatinga/cli` 3.14.1 (December 2026).

**What worked well**

* `dependsOn` + `${contracts.<name>.contractId}` placeholders: one `ctg deploy` deployed all three
  contracts in the right order and passed each ID into the next constructor. Zero IDs copied by hand.
* `buildRoot: "."` builds the whole Cargo workspace with one `stellar contract build`.
* A full-graph deploy also ran the wire hooks and generated TypeScript bindings for all three
  contracts; `ctg status` showed deployment, WASM hash, bindings freshness and the dependency
  edges in one table.
* `caatinga.artifacts.json` with build metadata (git commit, rustc, WASM checksum) makes deploys
  reviewable in git.
* `ctg read --expect` gave the demo script assertions for free.

**Friction**

1. **Version advisories are very noisy.** Testnet runs protocol 30, so we used Stellar CLI 30.0.1
   and `@stellar/stellar-sdk` 17.5.0. Caatinga last tested 28.0.0 / 16.0.1 and prints the
   `STELLAR_CLI_UNTESTED_VERSION` warning on every internal Stellar CLI call: about ten identical
   two-line warnings per `ctg deploy` or `ctg wire`. Everything still worked; one warning per
   command would be enough.
2. **`ctg doctor` cannot read workspace-inherited dependencies.** With
   `soroban-sdk = { workspace = true }` it reports `soroban-sdk: (not found in
   contracts/<name>/Cargo.toml)` for every contract, although the build is fine.
3. **Strings that look like aliases.** Repository slugs such as `kuboprotocol/gitmoon` are plain
   `String` arguments, but `ctg invoke` / `ctg read` try to resolve values of 3+ characters as
   Stellar CLI identities. We pass `--no-resolve-aliases` on every call and real `G...` addresses.
4. **No transaction hash for value-returning invokes.** `ctg invoke` printed the stellar.expert link
   for `register` and `publish` (void), but not for `fund` and `pay`, which return the new balance.
   We pulled those hashes from RPC `getEvents`.
5. **`postDeploy` invokes are not idempotent.** Re-running `ctg wire` re-submits every invoke hook,
   and our state-changing calls (register a repo) fail the second time. We kept wiring to
   `postDeployRead` checks only (each dependent contract must report the ID Caatinga injected) and
   moved state changes to `scripts/demo-testnet.sh`. A `once: true` flag or an expect-before-invoke
   guard would help.
6. **Undocumented: placeholders inside `expect.value`.** We used
   `{ matcher: "contains", value: "${contracts.registry.contractId}" }` in `postDeployRead`; it
   worked, but the docs only mention placeholders in `args` and `deployArgs`.
7. **i128 output is a quoted string.** `rewards.balance` prints `"30000000"` (with quotes), so a
   plain-string `--expect 30000000` is easy to get wrong; we used the `contains` matcher.
8. **Admin identity in CI.** `${source.address}` makes the throw-away CI identity the admin of
   every contract. There is no built-in way to hand admin to a multisig or a separate key after
   deploy; it has to be an extra hook or script.
9. **`deployArgs` values are string/number/boolean only.** Fine for addresses, but the reward token
   had to be resolved in TypeScript (`process.env.GITMOON_REWARD_TOKEN ?? USDC_TESTNET_SAC`), since
   there is no `${env.*}` placeholder.

## License

MIT
