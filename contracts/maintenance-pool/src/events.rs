//! Event definitions for the maintenance pool contract.
//!
//! This module contains all contract event structs, organized by category:
//! - Lifecycle events (initialization, pool creation)
//! - Pool operation events (deposits, withdrawals, reclaims)
//! - Admin events (pause/unpause, role changes, upgrades)

use soroban_sdk::{contractevent, Address, BytesN};

// ============================================================================
// Lifecycle Events
// ============================================================================

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContractInitialized {
    #[topic]
    pub admin: Address,
    #[topic]
    pub oracle: Address,
    pub treasury: Address,
    pub fee_bps: u32,
    pub recovery: Option<Address>,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoolCreated {
    #[topic]
    pub pool_id: u64,
    #[topic]
    pub sponsor: Address,
    pub token: Address,
    pub created_at: u64,
    pub creator: Address,
}

// ============================================================================
// Pool Operation Events
// ============================================================================

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoolDeposited {
    #[topic]
    pub pool_id: u64,
    #[topic]
    pub sponsor: Address,
    pub token: Address,
    pub amount: i128,
    pub balance: i128,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoolWithdrawn {
    #[topic]
    pub pool_id: u64,
    pub amount: i128,
    pub fee: i128,
    pub treasury: Address,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoolPaidTo {
    #[topic]
    pub pool_id: u64,
    #[topic]
    pub recipient: Address,
    pub amount: i128,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DepositReclaimed {
    #[topic]
    pub pool_id: u64,
    #[topic]
    pub sponsor: Address,
    pub deposit_index: u32,
    pub amount: i128,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoolSwept {
    #[topic]
    pub pool_id: u64,
    #[topic]
    pub recipient: Address,
    pub token: Address,
    pub amount: i128,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoolKeptAlive {
    #[topic]
    pub pool_id: u64,
}

// ============================================================================
// Admin Events - Pause/Unpause
// ============================================================================

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContractPaused {
    #[topic]
    pub admin: Address,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContractUnpaused {
    #[topic]
    pub admin: Address,
}

// ============================================================================
// Admin Events - Role Changes
// ============================================================================

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AdminChanged {
    #[topic]
    pub old_admin: Address,
    #[topic]
    pub new_admin: Address,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AdminRecovered {
    #[topic]
    pub recovery: Address,
    #[topic]
    pub new_admin: Address,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OracleChanged {
    #[topic]
    pub old_oracle: Address,
    #[topic]
    pub new_oracle: Address,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TreasuryChanged {
    #[topic]
    pub old_treasury: Address,
    #[topic]
    pub new_treasury: Address,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeeBpsChanged {
    #[topic]
    pub admin: Address,
    pub old_fee_bps: u32,
    pub new_fee_bps: u32,
}

// ============================================================================
// Admin Events - Upgrade
// ============================================================================

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContractUpgraded {
    #[topic]
    pub admin: Address,
    pub wasm_hash: BytesN<32>,
    pub version: u32,
}
