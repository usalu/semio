# BIM Pages checkout rebind and release r05

## Deployment checkout

The checkout at `/Users/ueli/Documents/bim.semio-tech.com` is clean at HEAD `0a1fab71a8f3097887200644a5a1dfc099a7c4a1`. Its Git index SHA-256 is `16762ddc2474f5aaeb64f139ff0704007b167066dcc3c2f247e217b522912661`. The former baseline rejected the checkout after the commit advanced.

`pages-rebind-baseline.ts` verified the unchanged 2,701-file physical inventory, executable bits, clean Git state and ancestor relation. It matched `index.html`, `release.json` and `storage-worker.js` at the new HEAD to the reviewed working release and checked HEAD and index again after reading. Capture run `20261231T191336549Z-68337-die77c` issued `🗑️generated/pages-resume-baseline-1231.json` with SHA-256 `92db643b435c7863605e409ff810d56bb7b22a3bb77635d63eb4e8d3801823a3`. The previous baseline receipt is still available.

The new checkout commit and the retained historical commit have separate identities. The current upgrade cohort covers the release at the new HEAD, while the retained commit `d1c7136d41ec3210b28b52beaf481dac68b9be8f` and archive `/Users/ueli/.sbct/pubtest` cover the earlier release. Independent verification found 1,343 retained-commit tree files and 1,346 current-cohort tree files with exact hashes, sizes and executable bits. Packaging, upgrade evidence and promotion now share the destination binding in `bim-pages-destination.ts`. Strict transport at the earlier committed cohort reads Git bytes from the explicit historical commit.

The installer rehearsed against the real checkout with a sealed two-file fixture in read-only mode. Run `20261231T191552278Z-98909-xzwgr1` confirmed the previous pin fails with `Pages HEAD changed` and the refreshed pin plans to retain 2,692 paths with nine old root files eligible for replacement. Real-cohort transport run `20261231T191637196Z-8907-pdwwz5` verified the three old root files and a retained byte range before and after each cohort switched to a synthetic candidate. This was transport verification. The browser and service-worker upgrade of the actual release still needs the real candidate. Read-only Git status and index readback after rehearsal confirmed the checkout was still clean.

## Native release and evidence

Release r05 folds the MEP route Finish guard and the Section key-copy fast path into r04. The MEP guard retains vertices and preview after Finish with fewer than two points or while the storey is unavailable. The Section fast path advances pending key-copy work before allocating visibility sets. The two reviews record exact postimages and focused test results. Run `20261231T191431252Z-81006-pc6oam` verified all 98 release preimages with 49 inherited from layers, 14 from frozen source and 35 additions.

- Review SHA-256 `6dc7f6514cbb89c0ce20ce674da5fa0ada505bd9343679ee8ccc4da93ce10820`.
- Selection SHA-256 `a07f766a1b893c5b8d9332aa438a9c558f725aa2e85807c7a7fbbfa43f5d8bb6`.
- Continuation `20261231T191500212Z-87526-sa8ikf` owns the release handoff while the original resolver and verifier continue.
- Browser-suite SHA-256 `e9b90a38c010eeaca14f47199c3da15ea6952a12074e5c6eafc232ddc7ba1882` across 89 files.
- Tests `20261231T191414585Z-77262-54oixa` and `20261231T191637194Z-8909-g4tnkh` passed 50 tests with 352 assertions. The finisher needed a 30-second test timeout after the initial five-second timeout expired mid-run.

The native resolver `20261231T160934492Z-52946-eoa579` remains at 248 of 254 workspaces. Its quick-mask Cargo child `20261231T183940590Z-43201-up4xk3` is queued for memory and swap admission. The available local and fleet evidence identified no matching completed result or ticket-owned stale resource to reclaim. The canonical source receipt and guarded build are pending. The native tests, mounted bilingual browser, performance, real upgrade and visual acceptance gates must pass before installing the candidate. The Pages checkout has received no new build.

The blockers skill report could not be recorded in the fleet log. Both `blocker_report` and `blocker_list` returned `blocker.store: corrupt event log: g1-server staged append size`, and the CLI reproduced the same error. The repository store was left for the origin's replica recovery. The capacity blocker remains documented here with request `b9b2162cc4a593ef04c891f1250c40bb`. The fleet suggestion is to make the stage locker reuse an authenticated exact lock receipt or dispatch the pinned workspace to a capacity-ready worker while retaining local admission guards.

At 19:19 UTC quick-mask finished successfully and the original resolver moved to 249 of 254. The new tile-cover Cargo workspace lock `20261231T191835069Z-33715-pdz5re` is queued for memory admission. The original resolver, verifier and r05 continuation remain live.

## Follow-up verification

The r05 rig source audit passed four tests and 64 assertions in `20261231T191938464Z-46704-66e47h`. It authenticates the route, regression fixture and Section source against the sealed review. Rust type checking and native rig execution remain pending. See [the rig source audit](bim-r05-rig-source-audit-1231.md).

The upgrade harness now allocates short, isolated Chromium profile roots directly under generated. Each proof still uses its canonical basename within a separate owned directory. Run `20261231T192157546Z-76961-b55svq` passed 33 tests and 223 assertions, including a SQLite path-budget oracle and the evidence reader's acceptance of the actual producer path. The current 89-file browser-suite SHA-256 is `458a4c7f2f06e9c079cc39887354c1144fc91f76b5795e792e832ce8ddf6fa45`, replacing the earlier digest in this report.

At 19:22 UTC tile-cover was still the native lock's active workspace, at 249 of 254. Its 512 MB request `e6ef166f228509bcde8b1954e607b45f` was 1,601 MB short under the swap guard, with no admission estimate. The r05 continuation remains active and the canonical release source receipt has yet to be issued.

## Pages rebind recovery

Packaging and acceptance used to key every checkpoint by source or candidate identity alone. A later checkout rebind could reuse an old package or encounter an immutable stale upgrade marker. The package now carries and checks the baseline pin and gets its own baseline-bound receipt. A native build remains reusable for the same source. Browser and speed checkpoints still use the same build, candidate and suite identity. The upgrade checkpoint and pending promotion review also include the exact baseline, so a rebind reruns upgrade checks and removes the stale approval path.

Run `20261231T192326128Z-93563-3zm0s6` reproduced the two receipt aliasing failures before the fix. Run `20261231T192412565Z-2212-4d0uxb` passed 39 tests across release artifacts, raw export, evidence, proof paths and promotion. Run `20261231T192426967Z-5236-f4z1dj` passed 21 tests with 137 assertions, including SQLite-vector cases for a package or upgrade marker copied from a foreign baseline.
