# Slow read-only commands: `repo claim list`, `repo capacity status`

Measured 2026-12-22 on g1-m03 with the installed generation `e0a8b1d3…` (built 2026-12-20). Neither command `exec`s to bun.

## capacity status (before: 2.1–2.4 s wall, 0.2 s user)

`sample` of the installed binary, main thread ≈1.82 s:

| part | ms | cause |
|---|---|---|
| `disk_admission::read_state` | ≈1310 | `nanosleep`: 8 retries (20+40+80+160+4×320) |
| `sealed_status::state` | ≈330 | drift checked per request batch |
| sessions section | ≈85 | registry `read_dir` |
| sampling `busy_cores` | ≈90 | measurement interval |

- Retry cause: the warden publishes `futileHostPass`; the installed binary embeds the older closed schema (the string does not occur in it), rejects the record and retried it as if it were in flight. The report then said "no warden state". The working tree already retries only transient faults (not my change); a binary older than the publication still reports no state, now without sleeping.
- Drift: 10 receipts hold 120 443 rows, 14 008 distinct.

## claim list (before: 0.5–2.4 s wall, ≈0 CPU)

- Waiting on NFS (`acdirmin=0`): every call lists the origins, then lists every claim folder, then fetches. Listing g1-m03 (3432 entries) took 4.4 s once, g1-m07 1.9 s; the deadline is 2.5 s, so large folders end up "unlisted".
- Rust also read the AppleDouble `._*` files as events (the TypeScript reader skips them): 1715 of 1844 model entries of g1-m03. Their names have no stamp, so they were fetched first.
- `claim add` of N paths did about 2N full reads.
- Origins that did not answer were replayed from the snapshot and still counted as fresh.

## Changes

- Claims read model: skips hidden names; asks known folders while the origins are listed; stores a directory stamp per source and skips the listing when it is unchanged (only when older than `listingSettleMilliseconds` and every listed event was fetched); unanswered origins count as unlisted.
- Claim command: `add` checks all paths, appends, confirms with one read; a stale confirming read is now reported.
- Capacity status: finished the half-done `LineSink` output conversion found in the tree (sections and disk used it, the renderer and the crate root did not); head lines are printed and flushed right after the observation; the sealed read runs concurrently; summary uses `compact_status`.
- Sealed drift: every distinct fact of all receipts is checked once, receipts are parsed concurrently; the receipt checks moved to `🌳️drift/🔍️facts`.

## Verification

- Passed: `semio-framework-filesystem-file-claims` 6/6, `semio-framework-repo-sealed-status` 6/6, Python claims oracle (0 mismatches).
- Not compiled or run: `semio-framework-repo-capacity-command` (its dependency `fleet-status-readers` failed: `📡️live/🦀️.rs` imports missing `format_dashboard_summary`, `DashboardAdmission`), the claim command crate, `semio-framework-repo-fleet-status-reader-signals` (compiles the changed drift collector; run stopped while queued on the coordinator's request), TypeScript claim tests.
- No after timing: no new binary was built. The 150 ms target is not shown to be met.

## Open

- Own claim folder changes often, so it is still listed in full; macOS writes a `._` sidecar per event, doubling the entries.
- `claim list` does not print snapshot rows before the store answers.
