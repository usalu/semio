# Concrete original failure projection work audit

Read-only audit of `🧵️job/⚠️failure/🫴️projection/🦀️.rs` and `🫴️projection/📸️snapshot/🦀️.rs`. The four named helpers call `view` on a typed root; their corresponding key helpers use the same path traversal and one terminal key lookup.

| Root | Reachable owners | Work per path position |
| --- | --- | --- |
| Source close | Fixed two-way discriminator to literal, ValueError or retirement | One fixed match; retirement children as below |
| Retirement | Fixed maximum seven-role optional field selection, ValueError, progress, nested boxed retirement, or the static null for absent progress override | One fixed optional-field scan and direct field/box access |
| Retirement receiving | Fixed six-role selection, then retirement, ValueError or progress | One fixed optional-field scan and direct access |
| Receiving primary | Delegates to complete native snapshot receiving projection; fixed receiving, allocation, decode, value, progress and retirement nodes | Receiving keys use a fixed 11-slot array; other direct arrays contain at most 13 slots, with constant-size refusal checks and accessors |

Both projection owners walk path components iteratively. A transfer between receiving and retirement projection code happens only after a component selects a child, so repeated delegation still decreases the unconsumed path. `OriginalRetirementFailure::child` is one `Option<Box<_>>` access; `retained_progress` is stored, not recursively recomputed. Allocation refusal `owned()`, request completeness, published receipt state and receipt refusal are fixed-field operations. A `ValueError` message and selected text are borrowed: projection does not scan or copy their bytes. Incoming key ordinals do not extend scans past each fixed array's end. These four roots do not reach the arbitrary `OriginalDomainProjection`, general Fault causes/params or a general user-owned DslValue; `NO_PROGRESS_OVERRIDE` is a static Null.

A conservative candidate for either view or key is checked `512 * (path.len() + 1)` units if a unit represents a fixed field or byte comparison. This leaves room for fixed-array construction and bounded comparisons against literal field names rather than assuming a single unit covers an entire scan. It is an engineering upper-bound proposal, not a formally certified instruction count: work units must be specified and tested by the actual owner, and it can exceed the 256-unit atomic-debt allowance. It must not be blindly applied to `OriginalTurnFailure` or `Fault`, which can reach dynamically dispatched domain projections or variable collections and need their own priced owners. Overflow must refuse.

This audit did not execute Rust, count compiled instructions, or change production source.
