# Handoff, 28 Dec 2026, 03:10 (stopped on the user's word; work continues in Codex)

All agents of the Claude session are stopped. No build, browser, or test of it is running. The only process left is `hold-copy.sh ~/.l/3f08/c/fcd5b40dd5ba` (a sleep loop that protects the sealed capture from collection; end it when the capture is no longer needed). Holds on 205b07b81843, 31ed1ffd3933, 4db0434695b0 and e054220a673b belong to other sessions.

## Published
- `~/Documents/procedural.semio-tech.com`: HEAD 868462c (site-c-final5, live). The working tree holds site-c-final7, uncommitted: 210 files verified. The user commits and pushes to `⛳wip`.
- final7 = published 26 Dec modules + bundle edits 30, 41 (repaint only), 43, 47, 48, 55, 56 (plus document port), 57, 59, 60.
- Measured: 2D single drag 8/10 on final4, 3/3 on final5, 3/3 on final7, 1/2 in the final run from the folder. Release to drawing 7.4-12 s. 6 of 6 rapid drags across final4/final5. Import of a stored document refused with records unchanged; a new one is kept. Zoom to fit works.
- Still broken there: reload of a saved document stuck in about half the tries (a small slider move rescues), Export Drawing gives nothing, 2D examples with many nodes, most 3D examples, 3D pill 7/8, own zoom not kept after a drag.

## Next step: interim build (sealed, never compiled in full, never run in a browser)
Capture `~/.l/3f08/c/fcd5b40dd5ba` = 7bc6452f715a + interim set c (reason field, flow-host cold fix, 3D example fixes, deadline counters, export, strings) + one-run-request + settle-only-computed + one-round-trip + one-call-per-window + preview-retention-own-effects + load-arrival-owes-previews.
Compile pre-check (metadata only, no link, no test code): procedural 463/463, draw 32/32, brep 261/261, math 31/31.
1. The compiler image `~/.l/3f08/x/p-16c1dec9/m` is unused: the Space programming session was stopped too (build ended 03:09). 8,430 MB are free, a full pass wants about 8.7 GB; its two leftover lanes `u/l/p2c3bfb` and `u/l/pb91ba3` may be removed (its owner said so). Architect still needs one round of about 95 min there (capture 4db0434695b0, `HANDOVER-2026-12-28.md` in ticket 26/12/26 ARCHITECT-SPACE-PROGRAMMING-RELEASE-READINESS): two full passes do not fit side by side, so agree on the order.
2. `repo cache gc` first (refuses while any build is active); main disk above 16 GB.
3. `ONLY=procedural ./next-capture.sh build ~/.l/3f08/c/fcd5b40dd5ba`, then ONLY=flow-extension-draw, -brep, -math. Estimate 60-80, 20-30, 30-45, 20-30 min. Copies go to `~/.l/3f08/keep-modules-1227/<name>-new2`; bridge.js must be rendered from the capture (HOST_CHANNEL 27, live tooling writes 28).
4. Known driver bug: "native-build-failed-only-on-compiler-admission-tempfail" after a successful second generation: start again.
5. `./site-int.sh shell` (Vite), `./site-int.sh module`, or fallback `./graft-final7.sh <module folder>`.
6. `./int-run.sh <site> a` (short 2D pass), then A, b, B, C; `./int-stop.sh` ends it. Table: `interim-acceptance-1228.md`. The new steps are only syntax-checked.
Publish only if nothing that works in final7 gets worse.

## Page patches
Applied series in `shell-release/`, waiting ones in `shell-release-next/`. 44 (node disable) and 50 (archive copy) only with a capture that has their Rust. 54 was replaced by 58 (logging). The type check of the series with 55-60 and the full harness have not run. `🗑️generated/site-int` was rebuilt with Vite at 02:48 without an error (page only, still the 7bc procedural); the agent was stopped before it confirmed that every final7 fix is in it, and it has not run in a browser.

## Large second build (release27)
Contains in addition: central retirement fix (bottom crate, nearly all units recompile), node disable, CopyDocumentArchive (command tag 52), fold-in-delivery-turn. Its full pre-check was interrupted, no result. None of the Rust laws has ever run (`run-laws.sh`; stop file `🗑️generated/laws/stop` is set).

## Findings worth keeping
- Slider stall: (1) document port dropped host effects (proven by serial number, 56), (2) patch 03 cancelled the evaluation at any extension refusal (proven, 57), (3) guest settles with queued nodes (interim), (4) a restored document never starts its evaluation (inferred, interim).
- Speed: `speed-timeline-1228.md`: about 11 extension rounds of 0.68 s, about 10 ms of computing each.
- 3D 7/8: restart loop, about 70 runs a minute, trigger unknown; the reason field in the interim build shows it (`localStorage SEMIO_RUNTIME_DIAGNOSTICS=1`).
- Why the flow engine stops on import is unknown; patch 60 only recovers.
- This Mac has been receive-only in the fleet since 24 Dec 10:04 (blocker g1-m02-469): live edits exist only here. Backup of 27 Dec 20:31: `~/.l/3f08/keep-live-1227` (later edits are not in it). Do not lift the marker without comparing.
- Log of everything: `coordination-1222.md`. The ticket is still open.
