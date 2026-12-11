# Draw Workflow Checks on the Held Prototype

The local Chromium checks used Draw component `20396f44b7c913e159b2bab07ae6034d8084dddf3eccd730f3e0433da4845b1a` with SwiftShader on macOS arm64. The browser receipt and three served core hashes matched the held publication. These runs exercise that guest and the local host. They do not establish the behavior of a newly built guest with the current Rust changes. [Publication identities](diagnostic-draw-cores.json)

## Import, Editing, and Grouping

The full base editor journey passed its 13 steps, including example changes, clipboard actions, folder attachment, pointer rectangle creation, undo and redo, PDF export, and reload. The corrected 48-shape workload verified editable layer count, exact 192 × 144 PDF dimensions, and independent interior and gutter pixel checks. The separate editing journey completed the 48-shape nudge and undo. The rasterized PDF changed by 288 pixels after the nudge and restored the exact prior digest after undo. [Browser baseline](draw-browser-baseline-dec10.md)

The 192-shape file imported first and as a replacement in fresh, controlled browser contexts. It also replaced the 48-shape document after a PDF download and after the full engagement-open, PDF verification, engagement-close sequence. The last control observed a 192-child logical tree with 54 materialized children and no console errors or warnings. The 768-shape file was accepted through the same actual picker and exposed exactly 768 editable children in a fresh drawing.

The grouping probe selected two imported sibling shapes using the actual artifact tree, dispatched Group through the command UI, and verified the new group's two children. Its independently rendered 48 × 24 PDF matched both expected shapes. No page errors were recorded. [Grouping probe](group-selection-browser.md)

The longer combined journey still stalled at the second import, including after the status check was moved after the tree check. The repeated edit journey subsequently timed out inside its selection/status predicate after the 48-shape case. The controlled import cases do not reproduce the longer combined failure. The productive-edits matrix now tests each scale in its own browser context. The combined journey retains its sequential replacement check and reports selected file metadata, guest command delivery, and the final logical count on timeout.

## Startup Sample

The separate startup probe reached canvas visibility after 6.192 s on a host already serving the playground. Browser worker messages placed bridge import at about 7 ms, bridge ready to primary core module at 501 ms, and primary core module to actor-ready at 31 ms. These are elapsed boundaries seen by the page. The 501 ms covers the overlapping fetch and compilation and does not provide separate durations. Canvas visibility and two presentation callbacks are different from the painted Demo pixel oracle.

The worker reported a version-qualified URL for each core. Playwright's exact unqualified URL assertion originally failed. The three actual reported URLs were then independently fetched and matched the recorded byte extents and SHA-256 values through another host invocation of the same pinned publication. The probe now validates the worker-reported URL and bytes directly. The per-navigation query currently comes from the kernel plugin source. Removing it requires a server route bound to retained artifact identity, since the current dev routes serve changing named destinations. [Startup probe](probe-startup-phases.ts) [Dev identity audit](startup-version-identity-dec10.md)

The corrected startup run independently verified the exact worker-reported primary core URL, all 202,771,274 bytes and the recorded SHA-256. It reached the visible canvas after 6.302 s on the probe clock with zero page errors.

## Large Editing and Export Limits

The isolated 192-shape edit run selected and imported 11,637 bytes, observed 192 logical layers, and produced three 384 × 288 PDFs through nudge and undo. An independent reread verified 288 changed pixels and the exact original digest after undo. The case still failed because the Artifact panel emitted a retained-renderer `AliasCapacity` fault. The current native source preserves an underlying document-assembly refusal in the diagnostic, which a rebuilt guest must exercise to determine whether that branch caused the observed fault. [Retained diagnostic](retained-alias-capacity-dec10.md)

The 768-shape edit control selected 46,605 bytes, issued two import commands through the file staging route, and observed all 768 logical children. The Artifact panel again reported `AliasCapacity`. The first real PDF export did not trigger a download within the 120 s test window. No edit or undo verdict at that size was obtained.

For the 48-shape browser PDF, the click completed at 552 ms, the download arrived at 15.506 s, and the independent PDF verification finished at 15.546 s on the same clock. About 40 ms elapsed after download. The native and TypeScript PDF writers now share the default graphics state across nodes. A neutral mixed-opacity fixture reduced the number of graphics-state objects from four to two and preserved independently rendered pixels. Browser latency for the updated guest is still unmeasured.

## Mixed SVG Replacement Control

The isolated intake controls used ordinary rectangles. The sequential workflow used rounded rectangles, ellipses and quadratic paths, and its document had an active folder attachment. The new intake matrix varies attachment and the intervening PDF export while sending the exact mixed SVG bytes through the real file picker. It waits for the persisted folder event log before starting an attached case and records the worker trace and last logical layer count for each upload.

The matrix generator was checked byte-for-byte against the original journey at 48, 192 and 768 shapes. Python ElementTree independently checked the dimensions, shape order and coordinates. These SVG inputs contain 2,814, 11,198 and 44,958 bytes. The browser matrix awaits a fresh component and has no mounted result yet. [Intake probe](probe-repeat-svg-import.ts)
