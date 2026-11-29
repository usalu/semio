READY: SP/H226/stage repaired (test only)

# H235: H226 hung-kill test no longer reads the real host

## Cause
`unit-cache/🧪️tests/🧯️stall/🟦️.ts` line 161 (`watch(sleeping,{queued:async()=>undefined},700)`) passed no `host` port, so `superviseStallV1` fell back to `readHostSampleV1()`: the REAL warden level, swap-out rate and load per core. On an idle worker the host is calm, cause `hung`, kill within 700 ms. On the coordinator (load 15-35, swap in use, warden above calm) the tree was judged `starved` (4x window = 800 ms > 700 ms), so `killed:false, cause:undefined`. The supervisor already had the port (`ports.host`); the sources are unchanged. The timing also ran on wall clock.

## Change (stage SP/H226/stage, test file only)
- Every supervisor case injects its host sample; the former line 161 gets a calm host; a new case with an unreadable host (`undefined`) is hung.
- The helper runs on a virtual clock (50 ms per table read, tree vanishes after the horizon) so the verdict depends on tick count, not on load.
- New sibling test: warden `danger`/`guard`, swap-out 50 MB/s, load 15000 bp each: not killed within 750 ms (1x window 200, extended 800), killed `starved` by 1600 ms; calm just below every line (49.9 MB/s, 14999 bp) is `hung`.
- The independent Python oracle and corpus are unchanged: the pure decision rules did not change. Bases of all 6 staged files equal live (checked after H232 landed).

## Proof
- Worker g1-m12 (production test-file remote port, proof slot): 13 pass, 0 fail, 50.3 s.
- Coordinator (one `bun test` process on the proof overlay, load 31): 13 pass, 0 fail, 20.6 s.
- Typecheck: never run in a window (08:32 addendum); the previous typecheck of the unchanged sources passed, the edited test is plain typed code. Hand over as typecheck by the train's gate.
- The real-process wrapRustcV1 tests in that file accept either cause and have wide windows; left unchanged.
