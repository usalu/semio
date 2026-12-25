# 🧭️ Next browser build: what goes into l1, in which order

Base: `/private/tmp/l1` (live of Dec 24, ~05:30 + second wave). The build starts only when the three loading/import faults are decided by the native mounted tests.

## Already in l1

- `exhausted-item-grant.patch`, `load-grant-sweep-test.patch`, `demo-hydrate-stall.patch`, `demo-paged-load-law.patch`, `demo-paged-load-sweep.patch`, `demo-load-command-sweep.patch` (needs `demo-load-command-sweep-fix.patch`), `paged-receiver-idle.patch`, `command-parent-threshold.patch`
- `contained-document-load.patch` (failed load keeps the actor)
- `demo-load-command-sweep-fix.patch` is in as well
- Web only (no Rust): `contained-restart-at-transport.patch`, `restart-keeps-document.patch`, `restart-unsaved-notice.patch`
- `photo-import-overflow-probe.patch`, `photo-import-probe-test.patch` (its `🎟️caller.json` hunk only for the probe run), `photo-import-probe-sizes.patch`: diagnostics, **take out before the browser build and before landing**, in reverse order

## After the mounted results, before the browser build

1. Corrections for the receipt fault, the paged load stall and the photo overflow, as found
2. `dropped-stroke-on-l1.patch` (a command admitted while another publishes was refused: a stroke was lost)
3. `held-strokes-react-on-l1.patch` (web only, dry run clean at 07:30), then the keyboard patches of the landing order (**they change Rust files**: 4, 19 and 13 `.rs`/`Cargo` entries for react selection, wgpu, lines)
4. `crate-splits-on-l1.patch` (surface-paint is over the limit, the renderer stage refuses it), then `artifact-access-caller-on-split.patch`; every further surface-paint patch on top of the split
5. Locks refreshed, limits checked for all crates of the renderer stage, `drawing-export` dependency lines (blocker g1-m18-846) checked

## Not in this build

Tiles (r6), partial images and region recomposite, held strokes on wgpu, PSD, content-aware fill, pen, layer styles, export profiles. They follow with r6.

## To check in the browser

- 15 loads on an empty origin (p6: 7 of 15 failed), Demo example opens, 500² / 1000² / 3000² photo, brush ms per frame, memory of the tab
- Many short strokes without a pause, none lost, undo in the right order
- Actor ends (forced): replaced without a page reload? Same document, layout, view, tool? Unsaved new document without a folder? Mode without an own folder (studio/host)?
- Document broken by an over-large edit: message instead of an empty window

- Added 07:39: `raster-caller-loan-on-l1.patch` is in l1. After the mounted results, still to go in: geometry's additional caller-loan patch (ApplyEnvelopes, MediaOut).
- `document-load-caller-loan.patch` (07:40, with `demo-load-bare-identity-law.patch`) **replaces** `load-ready-identity-work.patch`: applied on top of it, it rewrites those hunks. A rebuild of l1 from the base takes load-ready first and then this one.
- `exchange-identity-work.patch` (geometry) is the additional patch named above; it removes the two per-arm branches of `raster-caller-loan-on-l1.patch`. Held for after the mounted results (l1 closed).
- `exchange-identity-work.patch` is now in l1 (coordinator said take it).
- `turn-identity-work.patch` (geometry, moves the lender to the whole reactor turn and removes the exchange one; not compiled): second pass, only after the mounted results.

## Change of plan, 07:55

The next browser build comes from `/private/tmp/l2` (live now + landing manifest + the patches above), not from l1: live's stdio is whole again, so the state that lands is the state that is built. The files of l2 are put into the existing playground copy `/private/tmp/p6/app`, whose compiler images can be used again (new images would need about 27 GB). `l1` stays the place of the native loading tests; corrections found there go into l2 and r6.
