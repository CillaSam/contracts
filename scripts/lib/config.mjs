// Shared network configuration for deploy.mjs and invoke.mjs.
//
// Both scripts used to read RPC_URL / NETWORK_PASSPHRASE / NETWORK from the
// environment with their own copies of the defaults, so changing a default
// meant editing two files. This module is the single place those defaults
// live.
import { Networks } from "@stellar/stellar-sdk";

/** Default Soroban RPC endpoint (Stellar testnet). */
export const DEFAULT_RPC_URL = "https://soroban-testnet.stellar.org";
/** Default network passphrase (Stellar testnet). */
export const DEFAULT_NETWORK_PASSPHRASE = Networks.TESTNET;
/** Default network name recorded in deployment output. */
export const DEFAULT_NETWORK = "testnet";

/**
 * Resolve the network configuration from an environment object.
 * Empty strings fall back to the defaults, matching the previous `||` logic.
 *
 * @param {Record<string, string | undefined>} [env=process.env]
 * @returns {{ rpcUrl: string, networkPassphrase: string, network: string }}
 */
export function loadNetworkConfig(env = process.env) {
  return {
    rpcUrl: env.RPC_URL || DEFAULT_RPC_URL,
    networkPassphrase: env.NETWORK_PASSPHRASE || DEFAULT_NETWORK_PASSPHRASE,
    network: env.NETWORK || DEFAULT_NETWORK,
  };
}

const config = loadNetworkConfig();

/** RPC endpoint resolved from `RPC_URL`. */
export const RPC_URL = config.rpcUrl;
/** Network passphrase resolved from `NETWORK_PASSPHRASE`. */
export const NETWORK_PASSPHRASE = config.networkPassphrase;
/** Network name resolved from `NETWORK`. */
export const NETWORK = config.network;
