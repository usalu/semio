# Import Document trap: fields never initialised in the staged construction (2026-12-24, 21:10)

## Cause

The plugin instance is built field by field in raw memory, driven by a numbered inventory. Two owners had fields the inventory never wrote:

| Owner | Missing fields | Effect |
| --- | --- | --- |
| `ToolOperations` (`🧵️instance/👷️jobs/📥️staging/🧱️components`) | `held_view_lanes` (VecDeque), `held_view_lane_ticket` | dropping the instance walks a garbage deque: `out of bounds memory access` |
| `TimeTravelLedger` (`⏪️time-travel/📒️time-travel-ledger`) | `unfunded_turns` (u32) | the unfunded turn limit can trip at random |

In fresh, zeroed memory both work by luck. In reused memory they hold whatever was there before. Import Document is such a case: it replaces an instance after others have lived and died. Present in l2, l2n, l3 and live, for every plugin.

## Evidence

- Innermost frame of the trap (core of the 19:10 build, function 55193): drops an 88-byte entry made of one optional shared reference and six vectors. Its caller walks a VecDeque at offset 249,280 of a block that is freed with 250,464 bytes, alignment 16.
- `HeldViewLanes` is the matching entry: `u64`, `Option<Arc>`, six `Vec`.
- The initialisation inventory goes from `agent_lane_preview` (20) to `bounded_tool_proofs` (21).
- A scan of all structs written through `addr_of_mut!` (fields declared against fields written) found gaps only in these two owners.

## Fix

`staged-birth-missing-fields-on-l2n.patch`: `patch -p1 --dry-run` clean on l2n, l3 and live. Not compiled, not tested in the browser yet.

## Open

- Law: birth into memory filled with a non-zero pattern, then drop, for every staged owner (colour).
- Independent review of the scan: owners built through helper macros are not covered.
