# Fresh Draw Publication

The managed prototype component build completed at 07:05 UTC on macOS, with a successful 893-unit Wasm compile/link pass, sealed compiler provenance, descriptor generation and browser materialization. At 07:05:27 UTC the canonical source verifier reported this publication current against the live tree, with zero changed sources and zero changed contract sources.

| Receipt field | Value |
|---|---|
| Component SHA-256 | `b75d68151ae6ee9084054f4ff04605b88a98efc37e7219b590f8f6187ee2c7fc` |
| Component bytes | 173,644,481 |
| Source tree digest | `cb629697cb7445d7bd44ad0c8f6de19193252eea99424bf4614e3fa8f600aecb` |
| Semantic descriptor SHA-256 | `c232bd50049f4106e6689bd626321e1d7e2c3b4b1ada080b24d4711ed9d1ca46` |
| Compiler provenance SHA-256 | `8e220c5f6b3f306d361a65167c304a8afd5f13ff07d0aae67819c76f08b9f13f` |

This closes the earlier viewer module import and missing raster API compilation failures. The underlying permission writer remains unattributed. The build preflight restored three witnessed directory modes and the bounded local guard observed only those paths. The browser test requires the exact fresh receipt, full staged roster, and served core checks before and after the mixed 192 workload. At 07:06 UTC its 3,200 MB host grant was queued behind other managed work, so there is no mounted verdict yet.

[Build report](../../../../../../../.cache/b/r/m/components/runs/wIOWhEU/r/report.md) [Receipt verification and workload dispatcher](run-fresh-draw-browser.ts) [Mounted raster acceptance](viewer-mounted-raster-acceptance-dec10.md)

## Browser Artifact Identity

The production browser receipt verifier accepted all 41 staged files. Independent Python SHA-256 streaming agreed on all 41 files and 177,538,594 bytes. The large core is 173,557,201 bytes with digest `3fb37d5cc690c332418fb3dfa748634f7efd5834b12f33349c5334eb4cbea3ee`. Its two auxiliary cores have the same size and digest as the held publication. The previous core measured 202,771,274 bytes, so this publication carries 29,214,073 fewer primary core bytes. This is a staged transfer size comparison across two source generations. It cannot isolate one optimization or establish browser startup time.

## First Mixed-SVG Run

The first 3,200 MB browser request was waiting above the scheduler's reported host ceiling. I cancelled that request before it launched and restarted the same strict, single-page test against the verified digest with a 2,304 MB managed grant. Historical held-publication mixed and isolated controls were admitted under 2,304 MB. The revised request was still queued after 149 seconds while the MCP staging and disk maintenance grants were active. The mixed test now retains a bounded snapshot of the Artifact panel's DOM row and window attributes to distinguish claimed logical totals from the visible row roster. That snapshot is browser presentation evidence and cannot count guest assembly records.

## Split Managed Browser Run

The 2,304 MB combined request stayed queued, so I separated the server and browser reservations. The development host was admitted with 768 MB, refreshed activation, and started Vite on port 6066. A direct HTTP check at 07:12:42 UTC matched the exact staged receipt digest `9ade9c52fafc7b2a85dd8cd34325ebb8face3a1c3c506618d435c3c8adc254a4` and every byte of the three Wasm cores. The superseded combined request was cancelled before it ran. The browser has a separate 1,536 MB managed request and will reverify the full staged roster and hosted bytes around its workload. The host command retained the strict current-source policy. This is served-byte evidence, and Chromium execution is still pending.

## First Chromium Result

The single Chromium client was admitted at 1,280 MB after the 1,536 MB request waited past five minutes. It used the continuing strict host on port 6066. The test reverified the stage roster, the served receipt and all three served cores before and after the workload. It imported an 11,198-byte mixed SVG and saw all 192 logical layers in 2,522 ms from file selection. The Artifact panel still emitted `AliasCapacity` at reconcile generation 84, so the workload failed. Its post-fault DOM held seven tree rows. The root window had total 1, offset 0 and length 1; the nested SVG window had total 192, offset 0 and length 6. These are the observed presentation records, and the rejected candidate's assembly census remains unknown.

This confirms the panel failure on the newly built and independently verified guest after the original held-publication reproduction. The later live XML error-ownership and retained-label repairs occurred after the host pinned this component. The running guest therefore predates those repairs. [Retained diagnostic recovery](retained-assembly-diagnostic-recovery-dec10.md)
