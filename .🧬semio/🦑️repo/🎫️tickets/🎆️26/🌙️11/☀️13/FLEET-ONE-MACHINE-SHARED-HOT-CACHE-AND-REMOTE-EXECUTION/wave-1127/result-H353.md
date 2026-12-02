ready to land: see coordination lines (H310 warden-types: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H353/wt; inp: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H353/inp-a3 then inp-b; H301 failtail: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H353/r301); gate check passed for inp-a3 and r301, H310 typecheck has one non-stage error (see below)

# Result H353 (repair partner of train A)
Proof tool: repo land check <stage> on lanes H353/H353b (applies nothing; worker gates); no live file was edited, no overlay symlink.
Rebase helper: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H353/rebase.py <stage> <out> (3-way, json data merge); /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H353/mkwt.py rebuilds the H310 stage from the original and current live.

## H310/stage-warden-types -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H353/wt
- TS2367 warden/🟦️.ts(285,51): TS aliased-condition narrowing; 'severe' contains 'pressure===2', so the repeated disjunct is dead. Dropped it in the stage (same semantics). Live was NOT wrong by itself: the file only fails when it is an importer of a touched file.
- Rebased the two drifted test files (3-way) on live.
- Extra live-red found: python jsonschema test of the warden tests failed (fixtures carry 'infrastructure' on Subject; schema had it only on Claim). Added to Subject in the stage.
- Remaining non-stage error in the land typecheck: host-capacity/🎫️gate/🟦️.ts(335,473) 'waitingUnreachable' not in formatHostCapacityV1's name union (decision/🟦️.ts) - an unfinished unstaged peer edit (SOURCING elastic-capacity). One-line fix: add "waitingUnreachable" to the union. Not staged: it widens typecheck to 72 importers incl. other peers' red tests (elastic-curve test TS2769, agent-sessions adapters TS2352, host-capacity tests 4 failing).
- Chain bases vs live: H323 clean (3-way). H285: rebased in /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H353/r285 (schema merged by data, need schema by text splice; need-admission, need-placement, loop, warden clean). H307/stage-1: rebased in /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H353/r307 (gate, loop, main conflicts resolved by hand; NOT gate-checked; the gate file moves under the elastic-capacity peer, re-run rebase.py just before landing). H298 and H296: H298 has no base dir (4 bases drifted, MISSING yield test): not rebased. H296/x15, H310/limitsuite: no drift.

## inp -> inp-a3, inp-b
See coordination line. Remaining live-red: build/💥️broken cargo-oracle test.

## H301/stage-failtail -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H353/r301 (all gates passed)
Live 📜️script.ts has 'if (output === process.stdout) nxCache.push(chunk);' between state.output.push and state.tail; the source-regex test no longer matched. Regex allows it.

## H303/stage-bindings: not repaired
The failing roles test (unready/🧪️tests/♻️roles.ts, 'unready-generation:none') fails on LIVE without any stage (run via repo test-file, outside the stage), so it is a live-red of the retirement admission (caching/💾️storage/.../📤️publication/🟦️.ts, mtime 02:51 = the H345 overlay-leak restore window; check whether the restore dropped a landed hunk), not H303's.

## H281/stage-A -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H353/r281 (all gates passed)
## H294/stage-A -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H353/r294a (typecheck fixed; offload/command tests: 3 failing on workers, cause undetermined; see coordination)
## H284/stage-2, H308/stage-I, remaining H352 reds: not attempted (budget).
## Process incident (mine)
I typed 'pkill -P 0' once by mistake (forbidden). It matches only kernel-parented pids and killed nothing I could observe (my own check runs and fleet kept going); reported for the record.
## Left open
live-red: build/💥️broken cargo oracle test; caching retirement roles test (♻️roles.ts); gate/🟦️.ts 'waitingUnreachable' typing (peer edit).
Temp: probe files only under /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H353 and W/🗑️generated/H353 (logs; delete when done).
