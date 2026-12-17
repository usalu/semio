# Native Cargo physical host fallback

Cargo still uses one fresh, bounded Warden record when present. If the Warden report is absent, stale, invalid, or lacks usable volume facts, Cargo now asks the native disk authority to measure the current CAS, workspace, and machine-state roots. Machine-state redirection uses the shared placement protocol. The disk authority applies the authored hard watermark and bounded machine budget read to each volume and returns the smallest signed free-space margin. Cargo separately checks the compiler backing volume during new-lane placement.

The fallback uses the existing native partition observation and validates the checked-out storage laws through the existing scope reader. It checks cancellation before the scope read and between observations. It avoids directory census and reclaim. When a trusted scope or any required measurement is unavailable, the lane pool still falls back to its own backing-volume estimate. Full safety in this case requires an explicit unknown-host admission outcome. Existing warm lanes and unknown lane size need their own growth-bound verification.

## Verification

- Four neutral cases cover a redirected state volume with the tightest margin, two below-floor volumes, an unmeasurable root, and deterministic ties. Exact Rust selector, watermark math, and the previous seven Warden-record cases passed in 384 MB under Repo. Run: `20261217T081814254Z-49316-wlyyw6`.
- The updated exact-source driver also exercises the Cargo caller. Fresh publications trigger zero fallback reads, and stale, invalid, oversized, or missing publications trigger one read at the declared machine-state root. Cancellation propagates to the fallback. Run 20261217T082134213Z-52985-d3is48 passed with a 384 MB reservation.
- SQLite independently reproduced all four results in run `20261217T081814275Z-49317-ou0x6e`.
- No drive was filled, no storage was reclaimed, and no new signed CLI was installed. The witness uses synthetic partition observations. Actual distinct-volume behavior on macOS, Linux and Windows remains to be qualified through the public Cargo entry point.

[Volume custody audit](warden-disk-volume-boundary.md)
