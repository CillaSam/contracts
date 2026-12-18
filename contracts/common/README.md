# mergefi-common

Shared utilities used by the `escrow`, `milestones`, and `maintenance-pool`
contracts: storage key traits, TTL extension helpers, fee validation, and
payout splitting logic.

## `measure_transfer_delta`

Use `measure_transfer_delta` to wrap any user-initiated deposit — a transfer
*into* the contract that immediately credits an internal balance (escrow
funding, milestone funding, maintenance-pool `deposit`) — and use its
returned value, not the caller-supplied `amount`, for bookkeeping. It queries
the contract's actual token balance before and after the transfer, so it
protects against fee-on-transfer and rebasing tokens misreporting how much
the contract actually received.

It does **not** apply to outbound recovery functions like
maintenance-pool's `sweep`, which compute a surplus directly as
`actual_token_balance - internal_balance` rather than measuring a transfer's
before/after delta.

See the function's doc comment in `src/lib.rs` for the full edge-case
handling (zero vs. negative delta).
