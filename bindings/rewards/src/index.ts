import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CB5JXDEBPEVR5YTOZVPYUB2DOYR2APWCKT2RXU4YZMWKNTGXNNBQE5XY",
  },
} as const;