import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CDSHOOH3QMRVZ4EWZE3JLLKU6JBPLUME7HWYHZJUIELVIM4FAWZAXGRI",
  },
} as const;