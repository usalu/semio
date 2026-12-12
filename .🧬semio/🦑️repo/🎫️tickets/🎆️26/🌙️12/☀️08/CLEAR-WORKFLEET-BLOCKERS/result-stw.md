# Result STW: stale-copy sweep 14:55-15:10 (2026-12-11)

Method: find files with mtime in the window (excluding .cache, node_modules, tickets, .🧬semio, Cargo.lock), compare worktree with HEAD (13:12 snapshot) and HEAD~1 (12/09). A stale revert is a file whose HEAD hunks vanished while it equals HEAD~1 there.

## Classification (about 38 files, all at 15:01:59 or nearby)
(a) author edits relative to an unchanged HEAD (HEAD == HEAD~1 for these files), no revert possible: framework ui contract/declaration/limits/Tree/tui pty/job context/kernel json ui/retained widget-nodes, os plugin manifest (metadata, window-view), typed-command, node-tree, route-and-chrome, tool-run and builder-contract tests, replica state tests, door tests, process-tree, fem command-cost, generation3d unit, shooting create-shot.
(a) stale-base.ts: HEAD new file, only additions on top.
(a) hub/Cargo.toml: removes 13 workspace members whose directories do not exist in HEAD or worktree; deliberate cleanup, kept.
(b) stale reverts, restored from HEAD:
- span/🦀️.rs: `deny_unknown_fields` on serde attribute of TextSpan.
- maintenance-ladder/🦀️.rs: diagnostic line args `admission`, `pending`, `idle` (kept new `cx.renew_payload_page_grant()`).
- host-capacity decision tests/🟦️.ts: `lightLane:undefined` in session-cap test.
- host-capacity decision tests/native-cases.json: two HEAD cases (never measured cargo wrappers; three ramping cargo grants), kept the new patient-head case.
- browser-bundle inventory/🟦️.ts: `visitArtifactBytesV1` and streaming `fileDigest` (file was byte-identical to HEAD~1; restored whole from HEAD).
- decision/🎫️queue/🦀️.rs (mtime 15:45, partly restored by IN3): re-added install load in admit, idle-charge filter on cpu (2 places), `installing` free_load, room-rule hunk (room hoisted, min-need filter), `chargedMegabytes`. `ramp_slots` was already present. Newer `waiter.growth` hunks kept.
- decision/🟦️.ts, light-lane, 🦀️.rs: only additive newer work (lane-loan, spare terms); exports used by gate/tests still present.

## Verified by
- `repo test-file` decision/🧪️tests/🟦️.ts: 3 pass, 1 skip, 0 fail.
- `repo cargo check -p semio-framework-capacity-decision --lib --tests`: exit 0 (one pre-existing unused-qualification warning in eta).

## Not done / caveats
- Inventory 🟦️.ts test-file run refused by unrelated vitest foreignProjects config (`@semio-tech/s-spatial-kernel-semio-session` entry unresolved); inventory restore is a byte copy of HEAD, not run.
- span and maintenance-ladder edits not compiled (their crates not checked); span change is a one-attribute HEAD restore, ladder format args mirror HEAD exactly.
- native-cases.json restored cases were not run through the Rust-side native comparison.
- No repo tooling change in a binary sense; no INSTALL REQUEST.
