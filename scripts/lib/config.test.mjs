// Tests for scripts/lib/config.mjs.
//
// Run with: node --test scripts/lib/config.test.mjs
// or via:   npm test  (picks up scripts/lib/*.test.mjs via the glob)
import { test, describe } from "node:test";
import assert from "node:assert/strict";
import { Networks } from "@stellar/stellar-sdk";

import {
  loadNetworkConfig,
  DEFAULT_RPC_URL,
  DEFAULT_NETWORK_PASSPHRASE,
  DEFAULT_NETWORK,
} from "./config.mjs";

describe("loadNetworkConfig", () => {
  test("uses testnet defaults when env is empty", () => {
    assert.deepEqual(loadNetworkConfig({}), {
      rpcUrl: DEFAULT_RPC_URL,
      networkPassphrase: DEFAULT_NETWORK_PASSPHRASE,
      network: DEFAULT_NETWORK,
    });
    assert.equal(DEFAULT_RPC_URL, "https://soroban-testnet.stellar.org");
    assert.equal(DEFAULT_NETWORK_PASSPHRASE, Networks.TESTNET);
    assert.equal(DEFAULT_NETWORK, "testnet");
  });

  test("honours environment overrides", () => {
    assert.deepEqual(
      loadNetworkConfig({
        RPC_URL: "https://rpc.example",
        NETWORK_PASSPHRASE: Networks.PUBLIC,
        NETWORK: "mainnet",
      }),
      {
        rpcUrl: "https://rpc.example",
        networkPassphrase: Networks.PUBLIC,
        network: "mainnet",
      },
    );
  });

  test("treats empty strings as unset", () => {
    const cfg = loadNetworkConfig({ RPC_URL: "", NETWORK_PASSPHRASE: "", NETWORK: "" });
    assert.equal(cfg.rpcUrl, DEFAULT_RPC_URL);
    assert.equal(cfg.networkPassphrase, DEFAULT_NETWORK_PASSPHRASE);
    assert.equal(cfg.network, DEFAULT_NETWORK);
  });
});
