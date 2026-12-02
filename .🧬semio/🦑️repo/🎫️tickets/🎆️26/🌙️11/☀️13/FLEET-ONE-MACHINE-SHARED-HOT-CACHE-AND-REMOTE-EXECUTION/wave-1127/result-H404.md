# Result H404 (repair partner, wave 1201), rev 1 (01:35)
ready to land: n/a (repair partner; stages below, checks pending)

Stages (all in /Users/ueli/semio-wave-sp/1201/H404, bases refreshed only for merged files; old base contents recovered into <stage>/base so --rebase can merge). Tools: /Users/ueli/semio-wave-sp/1201/H404/restage.py, stale.py, findbase.py. Logs T/🗑️generated/H404/check-<id>.txt.
- H397: /Users/ueli/semio-wave-sp/1201/H404/H397 (gates/🟦️.ts merged: live landDebugLinesV1 probes version kept + stage landTypecheckLiveV1). check running.
- H382/stage-2: /Users/ueli/semio-wave-sp/1201/H404/H382s2 (invocation + land flow merged onto live; README and replica/🟦️.ts are based on H390's staged OUTPUT, so it lands after H390 via 'after'; replica import list = H390 probe import path + stage-2 trimmed list). Proof composite (H390 + stage-2 on live) /Users/ueli/semio-wave-sp/1201/H404/H382s2-proof check running.
- H373: /Users/ueli/semio-wave-sp/1201/H404/H373 (3 files merged; the earlier 'conflict' was a missing base dir). check running.
- H394: /Users/ueli/semio-wave-sp/1201/H404/H394 (snapshot ts + tests merged clean). check queued. Closure test live run: log check-... live-closure-test.txt (still capturing).
- H341: /Users/ueli/semio-wave-sp/1201/H404/H341 re-derived: live had already stripped the [DEBUG] tags, so the stage now only deletes the remaining debug lines (23 entries, 12 changed). check queued.
- H388: /Users/ueli/semio-wave-sp/1201/H404/H388 restaged WITHOUT its land/ gate changes (superseded by live limits/🐞️probes, which now covers print macros); only the 39 probe removals remain (after stage-H341-debug-prints). Not checked yet.
- r285 chain: /Users/ueli/semio-wave-sp/1201/H404/r285 (warden/🟦️.ts merged); r360 after stage-pause; r307 (merged vs live, warden files three-way merged on the new r285 output, after stage-pause); r298 after stage-pause, stage-toolchain-reread, H355-durations-journal-runs-status. r355 r355s3 r355del rx15 are fresh. Not checked.
Note: H390 (H411's) copy restaged at /Users/ueli/semio-wave-sp/1201/H404/H390 only as chain input for stage-2.

## rev 2 (01:58): posted to H403, handover
All stages above posted as RESTAGED/READY in coordination.md (merge-only, train checks) per the 01:50 rule. Only my H397 land check still runs (pid 13264/13286, log T/🗑️generated/H404/check-H397.txt, in the typecheck gate at 01:58); stopped my H373/H382s2/H394/H341 checks (none reached a verdict). Delete $HOME/.l-H404c when it ends.
Open: (1) H382s2-proof (H390 + stage-2 on live) never checked: needs one slot. (2) H394: closure test (build/📸️snapshot/🧭️closure/🧪️tests/🟦️.ts) live run `repo test-file` was still capturing; compare against stage (no `repo land proof` landed yet). (3) H388 and r285 chain not checked. (4) Tools: restage.py (merge stale stage files; bases recovered from rollback before/ images, other stages, git HEAD), stale.py, findbase.py in /Users/ueli/semio-wave-sp/1201/H404.
Lesson: a stage dir without base/<hash> files makes --rebase report "conflict" for every stale file; recover bases into <stage>/base/.
