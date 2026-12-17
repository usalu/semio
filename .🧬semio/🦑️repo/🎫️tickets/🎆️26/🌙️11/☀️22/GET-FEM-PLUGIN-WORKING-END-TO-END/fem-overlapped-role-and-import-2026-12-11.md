# FEM overlapped role switch and archive import: cause, measurements, fix (2026-12-11)

## Verdict

- The overlapped succession made the role switch slower, never faster: +0.28 s (2D) and +0.70 s (3D) on a fresh document, equal on a document with history. It is not wired any more; the shell uses plain succession again, with the progress row opened at the click instead of after the successor's open turns.
- The archive byte compare is innocent: the second capture costs 3-14 ms and the compare about 1 ms.
- `3d.io.import-archive` was NOT caused by either change. The overlapped code never ran in that flow (import goes through `switchToPluginApp(..., prepared)`, `prepare` is undefined there, the plan is never in-place, and no role switch happened before the row). The row failed because the import of a document with history takes 8-9 s in the guest while the harness assumed 5 s and edited the still-live predecessor, which the swap then sealed.
- The 3D boot-hang at `3d.view.per-window-state` and the 5-10 s `lang.en`/`reset-panels`/`tree` spikes of the same run did not reproduce (see below).

## Measurements (idle machine, headless Chromium, live servers 6086 and 6087)

Probe: `matrix-v3/ov-role-probe.mjs` (click, then every phase by `performance.mark`; new role visible = pressed button and the other role's chrome gone). Plain = the pre-overlap order (quiesce, seal, capture, create, restore, attach), reproduced from the same ports. Six switches each, ms.

| App | Document | Overlapped (live predecessor) | Plain | Median overlapped | Median plain |
| --- | --- | --- | --- | --- | --- |
| 2D | 1.3 KB | 1206 1211 1342 1488 1507 1745 | 975 1059 1069 1199 1247 1476 | 1415 | 1134 |
| 3D | 1.3 KB | 1484 1502 1639 1956 2219 2392 | 956 1006 1022 1160 1190 1630 | 1798 | 1091 |
| 3D | 5.4 KB (6 edits, 2 undos) | 7094 7778 9137 9296 | 7049 7866 8617 8827 | about 8400 | about 8200 |

Phase marks (3D, typical): overlapped create 750-1500 ms and restore 410-610 ms against plain create 500-900 ms and restore 250-470 ms. A live predecessor (render loop, results solve) competes with the successor's guest open and archive load for the same worker and main thread, so the work the overlap moves in front of the quiesce costs more than it saves. The recapture (3-14 ms) and the byte compare (about 1 ms) are noise. With a history the restore itself is 6-7.6 s and dominates both paths; overlap then buys only an interactive predecessor, not time.

Matrix rows on the code under test (quiet machine):

| Row | Overlapped (before fix) | Plain with early row (after fix) |
| --- | --- | --- |
| 3d.role.viewer-editor | 1413 ms (isolated), 1235 ms (long sequence) | 1384 ms (full 3D run `h1211d`, PASS) |
| 2d.role.viewer-editor | 1418 ms (isolated) | 1444 ms (PASS, run ov/31) |
| 3d.role.viewer-editor | | 1488 ms (PASS, run ov/30) |
| 3d.io.import-archive, 2d.io.import-archive | PASS on a fresh document | PASS with the completion wait (ov/30, ov/31) |

The fx-run medians (1716 to 2308 ms) were taken while cargo/rustc and two other matrix runs loaded the machine (`fx-run/load.log`: cpu up to 62 %, rustc running); under that load the same row measured 2777 ms (2D) and 1838 ms (3D).

First visible effect (Tasks row, `matrix-v3/ov-row-probe.mjs`, Tasks panel open, plain path with the early row): row visible after 64-230 ms (3D: 116 151 1487 180 963 228; 2D: 86 68 88 64 100 75), new role after 1.7-2.8 s with the panel open. Before the fix the row existed only after capture and the successor's three open turns (restore start, about 0.6-1.3 s).

## Root cause of the import failure

Trace of one failing run (`matrix-v3/ov-import-probe.mjs`, same preconditions as `res.error-caption, res.stability, io.*`, deterministic, 3 minutes):

- t = 0 file picked. `fem#2` activated at +19 ms. Its guest turns: 559, 579 (open), then 1468, 1454, 2395, 1812, 1097, 1086, 1782, 1445 ms of pure guest time (archive load of a 5.4-6.1 KB archive with edit/undo history; the 1.3 KB archive loads in 3 ms).
- The session swap (`quiesce`, `seal`, `create`, `publish`) runs at +8.3 to +9.5 s. Before it the predecessor `fem#1` is still the live session.
- The row waits at most 5 s for a pending caption, sees the old document already solved, and edits X on `fem#1` at about +7.5 s. At +8.3 s the swap seals `fem#1`: `shell.surface-switch.sealed-instance dropped action for fem#1 (patchNode)`, `input #74 patchNode refused: instance-sealed`. The edit is lost by design (the predecessor is sealed once its successor is committed); the row then reads the old value for 90 s.
- An edit made right after the file pick lands on the live predecessor before the swap; an edit made after the swap lands on the new document. Only the edit that straddles the swap is lost.
- Neither overlapped nor byte-compare code executed: in the failing sequences no role switch ever ran before the row; `exp.switch.*` marks of the import show only `quiesce, seal, create, retire-started, publish, seed, refresh` at one instant.
- Role switch then edit (overlapped and plain, wait 8 s): the edit lands in both (`ov-role-edit-probe.mjs`).

So the regression is the load time of a document with history in the guest (about 1 s per recorded step), which the harness mis-timed; it is guest work (wasm), not shell code. Open item for the guest owner: archive load must not replay each history step with a full solve (the same cost makes a role switch of a document with history take 7-9 s in either path).

Fix in this round (harness, the race itself): `matrix-v3/checks-core.mjs` `io.import-archive` waits for the completion notice (`Opened “…” as a new document`, polled on the page text up to 240 s) before it measures or edits. The product behaviour (predecessor interactive until the swap, edits to it refused after the swap with the localized toast) is unchanged and is intended.

## Boot-hang and load spikes

- `3d.view.per-window-state` boot-hang after a reload (421 s, `nodes=0`), `3d.lang.en` 10353 ms, `win.reset-panels` 5369 ms, tree rows 5.4-5.8 s: all in the fx-run, which overlapped three cargo/rustc builds and two other matrix runs (`fx-run/load.log`).
- Not reproduced: mini sequence `edit., res., io, clip, role, lang, theme, win, view` (ov/3: per-window-state PASS in 19 s, lang.en PASS 79 ms) and the full 3D run `h1211d` on the final code (per-window-state PASS in 20.4 s, no boot-hang).
- The reload happens in a fresh page; no overlapped code runs at boot. Not attributed to any of the changes; if it recurs under load, the first suspect is the dev-server module graph rebuilding while peers edit.

## Final runs and what blocks the rest

- On the final code, before the live guest broke: `3d --only role,io` (ov/30) 5 PASS (role 1488 ms, import-archive PASS), `2d --only role,io` (ov/31) 5 PASS (role 1444 ms, import-archive PASS), full 3D run `h1211d` role 1384 ms PASS, `view.per-window-state` PASS in 20.4 s, no boot-hang.
- Not re-verifiable now: since the FEM wasm was republished (served document 19:28Z, about 20:28 local) both apps panic in the guest on `noteShellCommand`: `plugin.guest-panic: ordered-map root must be explicitly retired before drop: OrderedMap<Option<String>> len=2 (semio-framework-value-ordered 🦀️.rs:105)`. 3D no longer boots under `run.mjs` (`BOOT-HANG ... nodes=20 modelView=0`, runs ov/40, ov/41, ov/42, probe p10), and 2D `io.export` has no download (ov/50, ov/51: export-failed with the same panic; `ov-export-probe.mjs` prints it). That is a guest regression from a peer's change, not TS shell code; the long-history import row (`res.error-caption, res.stability, io`) therefore could not be re-run with the completion wait. Its mechanism is proven by the probes above; re-run `node run.mjs 3d --only res.error-caption,res.stability,io` after the guest is repaired.
- The earlier boot-hang of the fx-run (`3d.view.per-window-state`) is the same class of event (a wasm republish while the run is live), which also fits the 5-10 s spikes.

## Changes

- `ShellHost/🛫️spawned-session/🟠️switch-plugin-app/🟦️.ts`: the document role switch is plain succession again (`createInstance` runs `transferDocumentSurfaceV1`); the `prepare` wiring and the overlapped imports are gone; the in-place plan is computed with `overlap: false`. The in-place port stays capability gated.
- `ShellHost/🔀️surface-switch/📄️document/🟦️.ts`: new `transferDocumentSurfaceV1` (+ `DocumentSurfaceTransferV1`): the Tasks row opens before the first capture, stays through attach, ends exactly once however the transfer ends; Cancel refuses the next step with an `AbortError` (create/restore guard), which releases the unpublished successor and unseals the predecessor (the existing `documentLoadCancelledV1` notice). Rust twin `transfer_document_surface` + `DocumentSurfaceTransfer` in `🦀️.rs`.
- Follow-up 1 (coordinator): the unwired overlapped unit is deleted, no dead code: `🔭️overlapped-surface` (TS, Rust twin, vector, tests, the `wgpu` mount), `sameDocumentArchiveV1`, the `prepare`/`prepare-aborted` steps and `prepare` port of `runSessionAppSwitchV1`, and the `overlap` capability and `overlapped-succession` path of the role-residency planner (TS, Rust twin, shared vector, tests). The measurements above are the record. Laws after the deletion: surface-document 24 and the other switch file 8 (32 TS), Rust twins `role::*` 3 and `document::*` 2 (scratch crate), all pass.
- Harness: `matrix-v3/checks-core.mjs` (`io.import-archive` completion wait); new probes `ov-role-probe.mjs`, `ov-row-probe.mjs`, `ov-role-edit-probe.mjs`, `ov-import-probe.mjs`; `ov-vitest.sh`, `ov-final-run.sh`.

## Laws

- Shared vector `📄️document/🧪️tests/🧫️fixtures/🔣️.json` key `transfer` (8 rows: row opens before capture and closes after attach; capture, create, restore, attach failure; cancel during capture; cancel during create; stale predecessor), event vocabulary `open, capture, create, restore, attach, release, finish`.
- TS: `🧪️tests/📄️surface-document/🟦️.ts` 24 tests pass (16 existing + 8 new `transfer:` rows) with the second file of the run: 32 passed in total (`NODE_OPTIONS=--experimental-transform-types bash ov-vitest.sh ...`).
- Rust twin: compiled in a scratch crate on private lane `C:\t\ov` (std-only `block_on` shim, `serde_json`, the document `🦀️.rs` through `#[path]`): both tests pass (existing preparation law and the new transfer law). Lane to be deleted.
- `tsc --noEmit` over the react package: no error in the touched files (309 lines of errors, all in peers' trees).

READY (TS live)
