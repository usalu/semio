# 🤝️ Handoff, 29 December 2026, 03:07

Everything is stopped: no agent, build, test run, browser or test server of this session is left. The ticket is open.

## Where things are
- **Current source: `~/.sbct/next`** (outside the repository, not versioned, not in live). All fixes since 28 December are there.
- `~/.sbct/ccy`: tree of build 18. `~/.frz/site-1228/{src,dist,deploy}`: site sources and output. `~/.sbct/live-merge`: overlay for live.
- `~/Documents/bim.semio-tech.com`: **build 17b, uncommitted**, beside the committed release (d1c7136). First visit and upgrade were not tested from this folder.
- Frozen builds: `~/.frz/site-1228-g` (16), `-h` (17), `-i` (17b), `~/.frz/site-1229-a` (18). Serve: `python3 -m http.server 6349 --bind 127.0.0.1 --directory ~/.frz/site-1228-i`.

## Known defects in 17b
1. Duplicate, Paste and Copy to storeys work once per document (found by reading; the browser check was stopped before a result). `✏️editor/🧰️kit` `IdMint::seeded`.
2. Clicks that wait for a busy program are lost when Escape, a tool or a window change follows. `input-order-1229.md`.
3. More than about 100 walls: slow; about 300: does not finish.
4. IFC export: beams and columns with a profile family lose their shape, then vanish on the next save.
5. Properties refuse elements the plan does not show. File > Open of a JSON export fails.

All five are changed in `~/.sbct/next`. Build 18 has 3, 5 and half of 4, not 1 and 2; it also has debug output (CLIPDIAG), so it is a test build only.

## Not proven
- `all6` (572 passed, 9 failed) was the last complete batch; later fixes to those 9 have not run.
- Never run: unit tests of the new room and energy calculation (tests-3, tests-4), editor-tests since 28 December 23:13 (then 62 passed, 8 failed), the regenerated office IFC fixture, gestures laws for chunks and one history row per wall, large_models laws.
- Rooms, areas, quantities, schedules of build 18 equal 17b (Demo, House, Office, House x3). The room and energy code changed again afterwards: repeat with `site/rooms-compare-1229.mjs`. Expected differences: only energy and gbXML surfaces of curved walls; areas, volumes and totals within 0.1 percent.
- Agents were stopped mid-work; the last full wasm check passed before the final edits. Check first.

## Next steps
1. `~/.sbct/cap.sh 3500 4 ~/.sbct/pchkcmd.sh` (component check).
2. `J=4 MEM=3200 ~/.sbct/gate.sh 1` (all suites in one run, log `~/.sbct/gate1.log`, failures: `python3 -I ~/.sbct/pan.py ~/.sbct/gate1.log`).
3. `LOCK=release J=4 MEM=3600 ~/.sbct/go.sh 19`, then `cd ~/.frz && python3 -I ~/.sbct/freeze.py site-1229-b`.
4. Browser: `site/rooms-compare-1229.mjs`, `many-edits-1229.mjs`, `large-1229.mjs`, `new-parts-1229.mjs`, `gate-1228.sh`; copy twice.
5. `~/.sbct/publish.sh` copies the packed build into the Pages folder (no git write).
6. Merge into live: `converge-live-1228.md`, "Prepared again, 2026-12-29". Live did not compile by itself (missing `admit_paged_file_action` default, unfinished xlsx edit). Nothing was written to live sources.

## Traps
- `repo capacity run` sometimes does not exit after its command (blocker g1-m15-673); `cap.sh` handles it. Waiting runs hold up to 850 MB each: queue one, not many.
- Builds are refused below 13.5 GB free disk. `~/.sbct/lanedups.py delete` clears old test units, only while nothing builds.

## Left to clean up at the end
`🗑️generated` in this ticket (about 860 MB), `~/.sbct/t`, old `~/.frz/site-*`, then `ticket_close`.
Unpacked on demand: `~/.frz/energy-lane-p98b3dd.tar.gz` (was a folder; the energy link scripts refer to it).

## Reports
acceptance-1228.md, release-1228.md, large-models-1228.md, latency-1228.md, live-fixes-ported-1228.md, live-fixes-missing-1228.md, live-fixes-missing-ui-1228.md, units-1228.md, native-tests-gestures-1228.md, input-order-1229.md, converge-live-1228.md
