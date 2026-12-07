import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CCVMSOSX7DT34U6HQLGCGTPGP7V5JPY27YAXVZIOH5CKJY2HLANLGJVD",
  },
} as const;