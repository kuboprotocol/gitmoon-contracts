# Composability risks and how GitMoon handles them

## 1. Dependency upgrades
Every contract has an admin-gated `upgrade(new_wasm_hash)` (what `ctg upgrade` calls). Upgrading
`registry` in place keeps its contract ID, so `releases` and `rewards` keep working without
re-wiring, but they also inherit any behaviour change instantly.

* **Interface drift.** `releases` and `rewards` call their dependencies through narrow
  `#[contractclient]` traits (`assert_maintainer`, `is_registered`, `is_published`). An upgrade that
  renames or changes those signatures breaks every dependent call at runtime. Rule: treat these
  functions as a public ABI; evolve by adding functions, never by changing them.
* **Semantic drift.** A registry upgrade that weakened `assert_maintainer` (for example dropped
  its `require_auth`) would otherwise let anyone publish or drain pools. Dependents therefore call
  `caller.require_auth()` themselves before asking the registry, so a weakened registry alone
  cannot authorize a payout.
* **Redeploy vs. in-place.** `ctg deploy --upgrade` creates a NEW contract ID; dependents still
  point at the old one. After redeploying a dependency, redeploy its dependents too (Caatinga's
  graph gives the order). Prefer `ctg upgrade` (in place) for dependencies.
* **Admin key.** The admin can replace code. In production it should be a multisig or a
  governance contract; the testnet demo uses a throw-away key generated inside CI.

## 2. Reentrancy
* Soroban does not let a contract be re-entered while it is on the call stack, so the classic EVM
  token-callback reentrancy cannot happen.
* `rewards` still follows checks-effects-interactions: balances are debited **before**
  `token.transfer`, and an explicit `Lock` flag in instance storage rejects nested entry
  (`RewardsError::Reentrancy`), so the invariant holds even if host rules change.
* The reward token is fixed at construction (USDC SAC). Accepting arbitrary tokens would let a
  malicious token run code inside `transfer`; that path does not exist here.

## 3. Trust in the token
The USDC SAC can be frozen or clawed back by its issuer like any regulated asset. A frozen pool
cannot pay out. This is inherent to USDC and is stated to users.

## 4. Authorization replay / confused deputy
`assert_maintainer` has no side effects: a stand-alone signature for it grants nothing. Inside
`publish` / `pay` the signature is bound to the exact arguments (repo, version, hash, contributor,
amount). Covered by `signature_without_nested_registry_call_is_rejected`,
`payout_signature_must_cover_nested_registry_check`, `non_maintainer_cannot_publish`,
`only_registry_maintainer_can_pay`.

## 5. Maintainer transfer
Permission lives only in the registry, so a transfer takes effect everywhere at once
(`maintainer_transfer_in_registry_propagates`, `maintainer_transfer_moves_payout_rights`).
A transfer needs both the old and the new maintainer's signature, so a repo cannot be pushed onto a
mistyped address.

## 6. State expiry (TTL)
Persistent entries are extended on every write. A repo untouched for months could expire, and
reads then behave as "not registered". Any write (or `stellar contract extend`) restores it. A
keeper job is on the roadmap.
