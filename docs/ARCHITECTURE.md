# Architecture

GitMoon is a code-hosting product. On Stellar it gets three small contracts that each do one job and
lean on each other instead of duplicating state.

```
                         ┌──────────────────────────────┐
                         │          registry            │
                         │  repo slug -> maintainer     │
                         │  register / transfer         │
                         │  assert_maintainer (auth)    │
                         └──────────────▲───────────────┘
                                        │ assert_maintainer(repo, caller)
                 ┌──────────────────────┼──────────────────────┐
                 │                      │                      │
┌────────────────┴─────────────┐        │        ┌─────────────┴────────────────┐
│           releases           │  is_published   │            rewards           │
│ publish(repo, ver, sha256)   │◄────────────────┤ fund(repo, amount)           │
│ verify / latest / versions   │                 │ pay(repo, contributor, amt,  │
└──────────────────────────────┘                 │     version)                 │
                                                 └─────────────┬────────────────┘
                                                               │ transfer
                                                       ┌───────▼────────┐
                                                       │  USDC (SAC)    │
                                                       └────────────────┘
```

Deployment graph (from `caatinga.config.ts`): `registry` → `releases` → `rewards`.
Caatinga deploys in that order and passes each contract ID into the next constructor
(`${contracts.registry.contractId}`, `${contracts.releases.contractId}`), so no contract ID is
ever copied by hand.

## Cross-contract calls

| Caller | Callee | Why |
|---|---|---|
| `releases.publish` | `registry.assert_maintainer` | only the current maintainer may publish |
| `rewards.fund` | `registry.is_registered` | no money into unknown repos |
| `rewards.pay` | `registry.assert_maintainer` | only the current maintainer may pay |
| `rewards.pay` | `releases.is_published` | every payout points at a shipped release |
| `rewards.fund` / `pay` | USDC SAC `transfer` | custody of the pool |

## Authorization model

`releases.publish` and `rewards.pay` call `caller.require_auth()` themselves, then call
`registry.assert_maintainer(repo, caller)`, which calls `caller.require_auth()` again. The signed
authorization tree is therefore:

```
releases.publish(caller, repo, version, hash)
  └─ registry.assert_maintainer(repo, caller)
```

The tests assert this exact tree (`env.auths()`), and also prove that a signature which covers
`publish` / `pay` but omits the nested registry call is rejected by the host.

## Storage

* Instance: admin, wired contract IDs, counters.
* Persistent: one entry per repo (registry), per release and per repo version list (releases),
  per repo balance / total paid and per contributor earnings (rewards).
* Every write extends the TTL by about 30 days.
