ready to land: see coordination lines (gate check passed cumulatively; land order: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H368/h285n, /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H368/h360n, /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H368/s307m, /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H368/s298n, /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H368/x15n); H368/live already landed by H359

# Result H368 (repair partner of train A, successor of H358)
Method: rebase3.py (H358 rebase2 + base copies by path) + git merge-file + hand resolution; proof = 'repo land check' on cumulative stages (/private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H368/c368 etc.), never land batch; no live file edited. One slip: a junk 'repo land check' with a '..' path (nonexistent target, refused at once, nothing touched).

## H368/live -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H368/live (LANDED by H359)
3 live typecheck reds: command/host 33,1292/1322 + slice-pool limit .d.mts (H356 slicedts content), active-build test (78,59): phase.removed is never[] in a union, cast to string[]. All gates passed.

## 'HOST_WARDEN_ENTRY_V1 not found'
Not a live fault: H362/s2 landed (09:13) the warden file, loop, main, sources test together. The red came from the chain cumulative stage carrying an old warden/🟦️.ts (from the h285 stage) beside the new loop. h285n re-merged on live.

## H285 -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H368/h285n
Replaces H358/h285 and H358/dwt (dwt redundant: H362/s2 landed the typings). The loop digest list is now data (warden schema Sources): the two yield files are entries there.

## H360 -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H368/h360n (= H358/h360, rebased clean on h285n)

## H307/stage-1 -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H368/s307m
Conflicts: decision (name union), gate (idle shrink block into live's elastic regrow line), main (beat start + live watermark), loop (imports, grant reader with live charge + stage fields, HOST_WARDEN_ENTRY_V1 + takeover args). ad-hoc-yield test: fixture head 9000 -> 8000 MB because live decision stops treating a head that exceeds the drained budget (8192) as the line (proved: debug print in a scratch clone showed headNeed 9000 > drainedBudget 8192); comment of the fixture updated, oracle unchanged. Not re-run: the real-holder warden e2e proofs of H311 (they ran in the 'repo land check' tests gate only as far as the selected files).

## H298/stage-decline -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H368/s298n
The stage had no base copies; rebuilt by hash from the H285/H282 stage trees. Merged on h285n + h360n: agent imports and refreshToolchain(), scheduler placement import; free-in-wire test (H355 stage-2, live) gets declined:null (typecheck TS2741). Needs a new rebase after H355/stage and stage-3 land (they change scheduler, placement, agent, offload admission).

## H296/stage-x15 -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H368/x15n
Hand merge in offload admission (live 'held' verdict + warden reason vs x15 'loaded'), gate fixture (4 stage cases appended to live's table, version 5, loadCases), oracle (host wait/held queue, loaded offers), gate test. Cases checked by hand against the merged gate: all four expected values hold.

## Proof
Cumulative stage /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H368/c368 (all above + H333's blockers test file, live typecheck TS2345 that H333 fixes): typecheck 42 s, suite-law 518 s, tests 233 s, limits: passed; ran on the coordinator (no worker free).

## Left open
H355/stage + stage-3 re-rebase of H298/H296 after they land; H333 must land (its blockers test file) before a stage that touches host-capacity decision.

## Added after H333 and H355 events
- s307m replaces s307n (H333 landed). Cumulative check of h285n,h360n,s307m,s298n,x15n passed (typecheck 49 s, suite-law 206 s, tests 299 s).
- H355: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H368/p355r, p355s3, p355del as in the coordination line; (1)+(2) check passed. s298q/x15q re-merged on top of H355, never gate-checked.
- Stopped on the coordinator's message (train A is H376/H377 now). Scratch: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H368 (delete ov-free; logs in /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H368/log), nothing under W/🗑️generated.
