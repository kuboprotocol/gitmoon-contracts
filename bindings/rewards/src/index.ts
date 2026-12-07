import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CC47WOSPCNR76YYUMSHLXI3MJOB2MRRP43FK5Q4GQSOY3QAO2GF3YU62",
  },
} as const;