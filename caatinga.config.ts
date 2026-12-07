import { defineConfig } from "@caatinga/core";

/**
 * GitMoon on Stellar — deployment graph.
 *
 *   registry  <──  releases  <──  rewards ──> USDC (Stellar Asset Contract)
 *      ^                             |
 *      └─────────────────────────────┘
 *
 * Caatinga sorts `dependsOn` topologically, deploys in that order and injects
 * each dependency's contract ID into the next constructor, so no contract ID
 * is ever copied by hand. IDs land in `caatinga.artifacts.json`.
 */

// Circle's testnet USDC (issuer GBBD47IF6LWK7P7MDEVSCWR7DPUWV3NY3DTQEVFL4NAT4AQH3ZLLFLA5),
// wrapped as a Stellar Asset Contract. Override with GITMOON_REWARD_TOKEN for another SEP-41 token.
const USDC_TESTNET_SAC = "CBIELTK6YBZJU5UP2WWQEUCYKLPU6AUNZ2BQ4WWFEIE3USCIHMXQDAMA";
const REWARD_TOKEN = process.env.GITMOON_REWARD_TOKEN ?? USDC_TESTNET_SAC;

const wasm = (name: string) => `./target/wasm32v1-none/release/${name}.wasm`;

export default defineConfig({
  project: "gitmoon-contracts",
  defaultNetwork: "testnet",
  // One `stellar contract build` for the whole Cargo workspace.
  buildRoot: ".",
  contracts: {
    registry: {
      path: "./contracts/registry",
      wasm: wasm("gitmoon_registry"),
      deployArgs: {
        admin: "${source.address}",
      },
    },
    releases: {
      path: "./contracts/releases",
      wasm: wasm("gitmoon_releases"),
      dependsOn: ["registry"],
      deployArgs: {
        admin: "${source.address}",
        registry: "${contracts.registry.contractId}",
      },
    },
    rewards: {
      path: "./contracts/rewards",
      wasm: wasm("gitmoon_rewards"),
      dependsOn: ["registry", "releases"],
      deployArgs: {
        admin: "${source.address}",
        registry: "${contracts.registry.contractId}",
        releases: "${contracts.releases.contractId}",
        token: REWARD_TOKEN,
      },
    },
  },
  networks: {
    testnet: {
      rpcUrl: "https://soroban-testnet.stellar.org",
      networkPassphrase: "Test SDF Network ; September 2015",
    },
  },
  // Bindings for the GitMoon web app (`ctg generate`, run automatically by `ctg deploy`).
  frontend: {
    framework: "vite-react",
    bindingsOutput: "./bindings",
  },
  // `ctg wire` (and every full-graph `ctg deploy`) re-checks the wiring on-chain:
  // each dependent contract must answer with the address Caatinga injected.
  postDeployRead: [
    { contract: "registry", method: "repo_count", kind: "read", args: {}, expect: { matcher: "reachable" } },
    {
      contract: "releases",
      method: "registry",
      kind: "read",
      args: {},
      expect: { matcher: "contains", value: "${contracts.registry.contractId}" },
    },
    {
      contract: "rewards",
      method: "registry",
      kind: "read",
      args: {},
      expect: { matcher: "contains", value: "${contracts.registry.contractId}" },
    },
    {
      contract: "rewards",
      method: "releases",
      kind: "read",
      args: {},
      expect: { matcher: "contains", value: "${contracts.releases.contractId}" },
    },
    { contract: "rewards", method: "token", kind: "read", args: {}, expect: { matcher: "contains", value: REWARD_TOKEN } },
  ],
  smoke: {
    reads: [
      { contract: "registry", method: "repo_count", expect: { matcher: "reachable" } },
      { contract: "releases", method: "registry", expect: { matcher: "reachable" } },
      { contract: "rewards", method: "token", expect: { matcher: "reachable" } },
    ],
  },
});
