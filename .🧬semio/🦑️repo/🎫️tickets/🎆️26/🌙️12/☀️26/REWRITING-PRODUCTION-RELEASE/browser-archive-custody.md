# Browser archive custody

The browser archive worker uses an IndexedDB transaction for each guarded write and a Web Lock for the tab's writer lifetime. A takeover advances a persisted numeric epoch. Each write, including a repeated byte sequence, checks that epoch before reporting success. Repeated data is acknowledged without rewriting the row. The stored archive remains intact on malformed input, quota refusal or stale ownership. Reads refuse newer stored format versions. Worker refusal headers now retain the browser error code exactly, so a writer conflict uses the existing divergence handling.

The eight neutral custody cases passed in 20261227T050339383Z-29905-lvzcjy. The combined size and custody run 20261227T050538873Z-37994-lbcow1 passed 16 tests and 103 assertions. An isolated Chromium run in 20261227T050538878Z-37993-bs1a9d passed cross-tab follower observation, writer-tab termination, epoch takeover, stale refusal and reload custody. The bundled lane had first exposed a browser dependency on a non-browser replication test module. The archive codec now has its own dependency leaf and reuses the replication wire primitives directly. Firefox's standard Playwright launcher failed to find its temporary profile in that run. The persistent-profile retry includes Firefox and WebKit.

Durable outbox replay now keeps invalid groups stored, reports them through the existing unsaved status and still restores unrelated valid rows. SQLite independently classified complete groups in 20261227T050703964Z-43537-4g4h4j, where all four checks passed. This worker policy does not infer a single edit from the total number of recorded rows.

The browser Document Library shell still has unresolved linkage. These checks cover isolated worker contracts and do not establish full rewrite release readiness.

The subsequent persistent-profile run 20261227T051045163Z-58739-2v9e2e passed in Chromium and WebKit. Each engine observed the write from a second tab, advanced ownership from epoch 1 to 2 after the writer closed, rejected the obsolete epoch and reopened the replacement after reload. Firefox's Playwright launcher still failed to find its profile in 20261227T050749265Z-46427-h6e4ak.

## Document Library integration

The page-owned library keeps the open program attached to its exact browser writer and exposes acknowledged save and follower status in the navigation bar. Selecting the current document keeps that active program in place. Reopening immediately after a close waits for the preceding exact writer grant to release. Follower writes stop before archive or image staging, keep admitted edits and the previous archive, and report follower status without restarting the write queue.

- Browser lane deletion and fencing, 10 tests and 78 assertions, `20261227T053206099Z-72631-bultjl`.
- Writer staging, failed attach, cancellation and reacquisition, 6 tests and 43 assertions, `20261227T053206099Z-72632-jei4h5`.
- Catalog selection failed on the old behavior in `20261227T053433825Z-12881-7581y9` and passed in `20261227T053458609Z-19896-obfbou`.
- Worker follower regression failed through the write path in `20261227T053653841Z-52344-hvf07j` and passed with local edits and saved archive intact in `20261227T053705541Z-55655-44kmgm`.
- JSDOM and Testing Library verified acknowledged save, pending edit, quota failure and follower wording in English and German, `20261227T053726980Z-61698-egr36d`.
- Archive export validation, local ownership and oversized content export passed in `20261227T053326594Z-94131-67ci5d`, `20261227T053326475Z-94129-vmfvvo` and `20261227T053326478Z-94130-07rqkx`.

The earlier Chromium and WebKit harness exercises the archive store with two tabs. The complete bundled app and its integrated Document Library still require release browser verification.

The full React library fixture against native IndexedDB reproduced Escape losing focus in Chrome and WebKit (`20261227T053951074Z-1026-byt79k`). Both browsers passed after restoring the invoking control, and verified persisted rename, cancelled and confirmed removal, empty catalog, and the German interface (`20261227T054011080Z-6360-mzarle`). The fixture mounts the library and store from live source and uses a synthetic document; it does not boot the rewriting plugin.

Renaming the current Browser Library document uses the exact writer of the visible program. Delete still obtains its own grant after the document is closed. This browser case failed on both engines before the change (`20261227T055154505Z-96475-9e39se`) and passed on Chromium and WebKit afterwards (`20261227T055229501Z-6537-kw8xod`).

The active browser document now supplies its acknowledged catalog name to the browser title and shell name control. Its name control opens the exact writer's rename form, and inactive/follower shell controls cannot submit a rename. Chromium and WebKit tested the transition from the original name through rename to the updated name in `20261227T055426794Z-37585-5m26cx`. The current full contribution entry still links 2,278 modules in `20261227T055426927Z-37586-jc54zv`.

For duplicate writes, the archive lane now uses the store's existing indexed byte comparison instead of calling a closure for every byte. A paired Bun benchmark compared equal 8 MiB responses at 32.92–34.17 ms versus 4.52–4.62 ms per comparison (`20261227T060905715Z-74074-tlyp8q`). This measures the comparison operation only. The neutral byte-view comparison fixture uses Buffer.compare as its independent oracle.
