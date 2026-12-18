# `mergefi-common`

Shared helpers used by all three contract crates (`mergefi-escrow`,
`mergefi-milestones`, `mergefi-maintenance-pool`): admin/oracle/treasury/fee
storage accessors, TTL extension helpers, fee-change and self-address
validation, and the split/fuzz test utilities. See `src/lib.rs` for the full
list of doc-commented items.

## `measure_transfer_delta`

Any entrypoint that pulls tokens from a user and records the amount
on-chain (`fund`, `contribute`, `deposit`, ...) should wrap that transfer in
`measure_transfer_delta` rather than trusting the caller-supplied amount,
so a fee-on-transfer or rebasing token can't desync on-chain bookkeeping
from the contract's real balance. Outbound-only paths that compute their
own amount from a direct balance read (e.g. maintenance-pool's `sweep`)
don't need it. See the function's doc comment in `src/lib.rs` for the full
signature and how to handle its signed return value (negative vs. zero vs.
partial delta).
