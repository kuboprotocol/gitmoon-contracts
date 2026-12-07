import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CAUKUIAS5FYNZTNYNNKEQR5PAZKH2BPM2C5XBJP4O3EBUF5V54JZ2ZKX",
  },
} as const;