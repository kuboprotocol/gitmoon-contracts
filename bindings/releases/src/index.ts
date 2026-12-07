import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CBHBMDOD6G7RSNDDPU4SMKWLAF37NVJYL6HHX7VT4AEQHM3ESECINODV",
  },
} as const;