# Contract Event Reference

Every `#[contractevent]` struct emitted by the `escrow`, `milestones`, and
`maintenance-pool` contracts, with its topic fields, non-topic (data) fields,
and the entrypoint(s) that emit it. Fields marked `#[topic]` in the source
are indexed as event topics; the rest are carried in the event's data
payload.

This is a reference for backend integrators indexing contract events; it does
not replace reading the source for exact types for each field.

## Escrow (`contracts/escrow/src/lib.rs`)

| Event | Topic fields | Data fields | Emitted by |
|---|---|---|---|
| `ContractInitialized` | `admin`, `oracle` | `treasury`, `fee_bps`, `max_sponsors`, `recovery` | `initialize` |
| `EscrowFunded` | `issue_id`, `sponsor` | `token`, `amount`, `deadline`, `target` | `fund` |
| `EscrowContributed` | `issue_id`, `sponsor` | `amount`, `total_amount` | `contribute` |
| `EscrowReleased` | `issue_id` | `amount`, `fee`, `treasury` | `release` |
| `EscrowPaidTo` | `issue_id`, `recipient` | `amount` | `release` (once per recipient, before `EscrowReleased`) |
| `EscrowRefunded` | `issue_id` | `amount` | `refund` |
| `EscrowRefundPaid` | `issue_id`, `sponsor` | `amount` | `refund` (once per sponsor, before `EscrowRefunded`) |
| `EscrowDeadlineExtended` | `issue_id` | `old_deadline`, `new_deadline` | `extend_deadline` |
| `EscrowKeptAlive` | `issue_id` | — | `keep_alive` |
| `ContractPaused` | `admin` | — | `pause` |
| `ContractUnpaused` | `admin` | — | `unpause` |
| `AdminChanged` | `old_admin`, `new_admin` | — | `set_admin` |
| `AdminRecovered` | `recovery`, `new_admin` | — | `recover_admin` |
| `OracleChanged` | `old_oracle`, `new_oracle` | — | `set_oracle` |
| `ContractUpgraded` | `admin` | `wasm_hash`, `version` | `upgrade` |
| `TreasuryChanged` | `old_treasury`, `new_treasury` | — | `set_treasury` |
| `FeeBpsChanged` | `admin` | `old_fee_bps`, `new_fee_bps` | `set_fee_bps` |

## Maintenance Pool (`contracts/maintenance-pool/src/events.rs`)

| Event | Topic fields | Data fields | Emitted by |
|---|---|---|---|
| `ContractInitialized` | `admin`, `oracle` | `treasury`, `fee_bps`, `recovery` | `initialize` |
| `PoolCreated` | `pool_id`, `sponsor` | `token`, `created_at`, `creator` | `create_pool`; also `deposit` when it implicitly creates a new pool |
| `PoolDeposited` | `pool_id`, `sponsor` | `token`, `amount`, `balance` | `deposit` |
| `PoolWithdrawn` | `pool_id` | `amount`, `fee`, `treasury` | `withdraw` |
| `PoolPaidTo` | `pool_id`, `recipient` | `amount` | `withdraw` (once per recipient, before `PoolWithdrawn`) |
| `DepositReclaimed` | `pool_id`, `sponsor` | `deposit_index`, `amount` | `reclaim_deposit` |
| `PoolSwept` | `pool_id`, `recipient` | `token`, `amount` | `sweep` |
| `PoolKeptAlive` | `pool_id` | — | `keep_alive` |
| `ContractPaused` | `admin` | — | `pause` |
| `ContractUnpaused` | `admin` | — | `unpause` |
| `AdminChanged` | `old_admin`, `new_admin` | — | `set_admin` |
| `AdminRecovered` | `recovery`, `new_admin` | — | `recover_admin` |
| `OracleChanged` | `old_oracle`, `new_oracle` | — | `set_oracle` |
| `TreasuryChanged` | `old_treasury`, `new_treasury` | — | `set_treasury` |
| `FeeBpsChanged` | `admin` | `old_fee_bps`, `new_fee_bps` | `set_fee_bps` |
| `ContractUpgraded` | `admin` | `wasm_hash`, `version` | `upgrade` |

Note: `set_withdraw_cap` does not currently emit a dedicated event; the
updated cap can be read back via the contract's view functions.

## Milestones (`contracts/milestones/src/lib.rs`)

| Event | Topic fields | Data fields | Emitted by |
|---|---|---|---|
| `ContractInitialized` | `admin`, `oracle` | `treasury`, `fee_bps`, `max_sponsors`, `recovery` | `initialize` |
| `MilestoneCreated` | `milestone_id`, `sponsor` | `token`, `amount`, `deadline` | `create_milestone` |
| `MilestoneContributed` | `milestone_id`, `sponsor` | `amount`, `total_budget` | `contribute` |
| `MilestoneAllocated` | `milestone_id`, `issue_id` | `amount` | `allocate` |
| `MilestoneDeallocated` | `milestone_id`, `issue_id` | `amount` | `deallocate` |
| `IssueReleased` | `milestone_id`, `issue_id` | `amount`, `fee`, `treasury` | `release_issue` |
| `IssuePaidTo` | `milestone_id`, `issue_id` | `recipient`, `amount` | `release_issue` (once per recipient, before `IssueReleased`) |
| `MilestoneCancelled` | `milestone_id` | `refunded_amount`, `permissionless` | `cancel_milestone`, `cancel_milestone_after_deadline` |
| `MilestoneRefundPaid` | `milestone_id`, `sponsor` | `amount` | `cancel_milestone`, `cancel_milestone_after_deadline` (once per sponsor with unspent budget) |
| `MilestoneKeptAlive` | `milestone_id` | — | `keep_alive` |
| `ContractPaused` | `admin` | — | `pause` |
| `ContractUnpaused` | `admin` | — | `unpause` |
| `AdminChanged` | `old_admin`, `new_admin` | — | `set_admin` |
| `AdminRecovered` | `recovery`, `new_admin` | — | `recover_admin` |
| `OracleChanged` | `old_oracle`, `new_oracle` | — | `set_oracle` |
| `TreasuryChanged` | `old_treasury`, `new_treasury` | — | `set_treasury` |
| `FeeBpsChanged` | `admin` | `old_fee_bps`, `new_fee_bps` | `set_fee_bps` |
| `ContractUpgraded` | `admin` | `wasm_hash`, `version` | `upgrade` |
