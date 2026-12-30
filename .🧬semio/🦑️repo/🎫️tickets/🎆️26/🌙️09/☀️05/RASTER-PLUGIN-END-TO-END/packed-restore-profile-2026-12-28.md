# Packed Raster restore profile, 28 December 2026

The [staged Pages checkout](/Users/ueli/Documents/image.semio-tech.com) still matches the R9 release receipt. Run `20261228T072151144Z-42272-qe4ydv` passed the pixel comparisons and restored the large Merge Down drawing in 69.78 seconds after shell mount. Chromium recorded CPU samples and the existing worker turn marks.

The hot worker was active for 64.17 of 70.88 sampled seconds. WebAssembly accounted for 29.71 seconds of its sampled self time. The remaining samples included generated component interop, both operation and WASI clocks, and garbage collection. The shipped Wasm has no function names. The JavaScript clock calls are identifiable from their sampled paths. The trace cannot assign them to individual Rust callers.

Of 619 guest turns without a command page, 552 ended at the drive budget and occupied 57.903 seconds. The 12,759 turns carrying 4 KiB command pages occupied 1.899 seconds inside the guest and 2.231 seconds through the worker turn. These are paired performance-measure spans. The worker spans and CPU profile overlap. See [the history work audit](r9-history-atom-audit-2026-12-28.md) and [the clock audit](pages-restore-clock-audit-2026-12-28.md).

## Archive verification

The committed SPR verification path had passed each body byte separately into the frame verifier. The live reader now borrows contiguous original page prefixes under the existing copy grant and falls back to scalar reads for other sources. It preserves the exact consumed receipt, rejection cursor, and frame publication after verification. The streaming verifier hashes and checks ordinary body runs in a slice. Frame metadata, the commit, and the trailer retain scalar handling.

The page-boundary fixture went from the expected missing-path failure in `20261228T073203888Z-64468-v7zypy` to 44 passing assertions in `20261228T073328771Z-67396-4fyn5u`. It reassembles frames across three-byte page boundaries with the independent LEB128, CRC-32C, and SQLite checks. The production frame reader and verifier passed 36 scalar-versus-page cursor, credit and rejection cases in `20261228T074144907Z-84913-zzn509` with the first-party hash and CRC implementation and fixture-level admission ports.

The [verifier report](retained-spr-body-slices-2026-12-28.md) records 287 differential cases with production hash and CRC, nine cancellation cuts, and a third-party checksum oracle. Its four 512 KiB body benchmark measured 16.64 ms with scalar pushes and 5.88 ms with 4 KiB slices on this host. This measures the isolated verifier. Full native Cargo tests were cancelled when their normal entry points selected online fetching for missing crates. The offline component relink was submitted as `20261228T074350580Z-89774-blzks2` with the exact three production files in the private source mirror and the prior component preserved.

## Canvas layout

The original main-thread profile attributed 6.11 s of bounding-box reads to the panel tab placeholder's layout effect. A shared-worktree change had already moved that measurement to ResizeObserver and its [targeted mounted regression](panel-chrome-measure-2026-12-28.md) passed. The containing shared UI suite had 15 failures. That single production file was included in a private minified bundle for comparison.

The candidate passed its packed smoke test and pixel-exact Merge Down scenario with the main-thread-only capture in `20261228T073610839Z-73249-8p8fjb`. The shipped tab placeholder call site disappeared. About 6.69 seconds of sampled bounding-box calls appeared in the Canvas dock hook that reads the host and all start-band positions and recreates observers on every render. Reopen took 74.06 seconds in this run. The two captures used different profiler modes and run conditions, so the numbers do not establish an end-to-end speed improvement. A coalesced dock measurement is undergoing focused verification in the shared worktree.

The full candidate CPU trace attempt was cancelled by the host at 4,169 MiB against its 3,604 MiB browser cap. The lower-overhead capture passed under that same guard. The trace gate now bounds its wait for Chromium's final trace event and preserves failures from the underlying restore.

The [coalesced dock observer](navbar-band-measure-2026-12-28.md) passed its final mounted regression in `20261228T074657320Z-96901-zzpyix`, including a red-to-green test for irrelevant document mutations. The [hop timeline optimization](r9-hop-timeline-audit-2026-12-28.md) leaves the bounded trace rings active and makes the extra User Timing mirror opt-in. The real-timeline and SQLite oracle passed, as did a test that two default tracers share one listener while keeping independent rings. The final browser source preflight included both changes.

At the latest check, the actual Pages receipt still matched R9. The offline native build `20261228T074350580Z-89774-blzks2` and the frontend build `20261228T074744841Z-98557-gk9js2` both cleared the disk guard and remained in the memory queue. Removing old isolated component outputs reclaimed 1,018 MiB. The fleet test request `20261228T074709754Z-97400-2iiiyq` refused to dispatch because the local replica cut remained stale. The native runs stay under the existing guard. The frontend build is followed by a private packed smoke test and main-thread Merge Down profile. A production Pages update still requires the exact native component, the full release gate, and comparison of the installed checkout.


## Frontend candidate against the unchanged R9 native module

The private minified Vite build `20261228T074744841Z-98557-gk9js2` completed and wrote 69 browser runtime files from 11 completed artifacts. The packed proof `20261228T080557586Z-40524-rdc14v` started in 1.67 s, passed PNG import, settled Enter drawing, pointer stroke, and exact undo/redo, with 1,007 MiB peak browser resident memory. This was the private proof, with its normal proof-only license placeholders.

Main-thread Merge Down profiling `20261228T080633256Z-41898-sogifw` passed import, edit, undo, redo, document reopen, and pixel export. Reopen took 94.08 s and reopen plus export 100.31 s. Peak browser resident memory was 1,417 MiB. The comparison run had a 75.85 s profile with 7.49 s sampled in `getBoundingClientRect`. The new profile spans 96.24 s with 10.42 s in that DOM API. The new profile does not establish a reopen speedup. It no longer attributes the prior 6.69 s stack to the immediately measured Canvas dock, and attributes 9.51 s to the sticky-band bounds helper under the window utility overlay's layout effect. Packed offsets in `chunk-DokLC_8R.js` are line 31091 column 437215 for the helper and line 31096 column 199763 for the overlay observer. The profile only samples the main thread.

The exact native build was still queued for memory at the latest check. The actual Pages checkout remains at the accepted R9 receipt while the new native output and integrated candidate gates are pending.


## Window measurement candidate and full staging gate

The [Window observer and Search changes](window-pane-measurement-2026-12-28.md) were included in minified bundle `20261228T081849773Z-69907-6mrdkg`, along with the already tested oversized batch fix. Only the tested Window sections and scheduler helper were overlaid into the frozen frontend. The component remains the accepted R9 native module.

Private proof `20261228T081942771Z-71545-7gpr9f` passed startup, PNG import, settled Enter drawing, pointer stroke, undo and redo with 902 MiB peak browser resident memory. Main-thread profile `20261228T082019992Z-72629-922y5w` passed Merge Down, exact undo and redo, reopen and pixel export with 1,572 MiB peak. Restore was 85.83 s and restore plus export 89.97 s. Compared with the immediately previous profile, the exact Window sticky-band parent sampled 0.023 s, down from 9.51 s. Total `getBoundingClientRect` sampling was 8.55 s, down from 10.42 s. The remaining 7.88 s was under NavbarBand's separate ResizeObserver and MutationObserver callback at `chunk-dlS73MT_.js:31091:476190`. Reopen remains slow overall, and different host conditions prevent attributing elapsed-time differences to the frontend alone.

Full release stage `20261228T082324651Z-77823-60zgwh` is running against this exact built frontend and the accepted R9 native module. The stager checks legal and Wasm provenance and scans the candidate before testing. It updates the Pages checkout only after the full desktop, settled-tools, and device suite passes. Independent file comparison and Firefox smoke follow a successful stage. The newer native verifier build remains queued separately.


The full release stage completed at 08:43 UTC, including its independent file comparison and Firefox acceptance. The [release verification](release-verification-2026-12-28.md) records the current checkout receipt and exact scope. The native relink gained admission during that run and was compiling its Rust dependency closure when checked next.
