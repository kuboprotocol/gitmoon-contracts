#!/usr/bin/env bash
# GitMoon cross-contract demo on Stellar testnet, driven by Caatinga.
# Contract IDs are never typed: ctg resolves them from caatinga.artifacts.json.
#
#   1. registry.register        maintainer claims a GitMoon repo
#   2. releases.publish         -> registry.assert_maintainer   (cross-contract auth)
#   3. releases.verify          public hash check
#   4. rewards.pay (negative)   -> registry + releases; must fail: empty pool
#
# Usage: SOURCE=deployer bash scripts/demo-testnet.sh
set -euo pipefail

NET="${NETWORK:-testnet}"
SRC="${SOURCE:-deployer}"
ME="$(stellar keys address "$SRC")"
REPO="${REPO:-kuboprotocol/gitmoon-$(date +%s)}"   # unique per run, so the demo is repeatable
VERSION="v0.1.0"
# The "release artifact" is the rewards contract WASM itself: GitMoon notarizes its own build.
WASM="target/wasm32v1-none/release/gitmoon_rewards.wasm"
HASH="$(sha256sum "$WASM" | cut -d' ' -f1)"

say() { printf '\n== %s\n' "$*"; }

say "maintainer: $ME"
say "repo: $REPO  version: $VERSION  sha256: $HASH"

say "1) registry.register"
npx ctg invoke registry.register --network "$NET" --source "$SRC" -y --no-resolve-aliases \
  -- --repo "$REPO" --maintainer "$ME"

say "registry.maintainer"
npx ctg read registry.maintainer --network "$NET" --source "$SRC" --no-resolve-aliases -- --repo "$REPO"

say "2) releases.publish  (releases -> registry.assert_maintainer)"
npx ctg invoke releases.publish --network "$NET" --source "$SRC" -y --no-resolve-aliases \
  -- --caller "$ME" --repo "$REPO" --version "$VERSION" --hash "$HASH"

say "3) releases.verify (expect true)"
npx ctg read releases.verify --network "$NET" --source "$SRC" --no-resolve-aliases \
  --expect true -- --repo "$REPO" --version "$VERSION" --hash "$HASH"

say "3b) releases.verify with a wrong hash (expect false)"
npx ctg read releases.verify --network "$NET" --source "$SRC" --no-resolve-aliases \
  --expect false -- --repo "$REPO" --version "$VERSION" --hash "$(printf '0%.0s' {1..64})"

say "releases.latest"
npx ctg read releases.latest --network "$NET" --source "$SRC" --no-resolve-aliases -- --repo "$REPO"

say "4) rewards.balance (pool is empty until someone funds it with USDC)"
npx ctg read rewards.balance --network "$NET" --source "$SRC" --no-resolve-aliases -- --repo "$REPO"

say "4b) rewards.pay must FAIL with InsufficientBalance (rewards -> registry -> releases -> pool check)"
if npx ctg read rewards.pay --network "$NET" --source "$SRC" --no-resolve-aliases \
  -- --maintainer "$ME" --repo "$REPO" --contributor "$ME" --amount 1 --version "$VERSION"; then
  echo "UNEXPECTED: payout from an empty pool succeeded" && exit 1
else
  echo "OK: payout rejected as expected (empty pool)"
fi

say "done"
