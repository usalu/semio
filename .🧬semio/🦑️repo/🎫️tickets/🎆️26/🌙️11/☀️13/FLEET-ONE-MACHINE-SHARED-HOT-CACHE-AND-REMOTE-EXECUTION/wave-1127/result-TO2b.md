ready to land: /Users/ueli/semio-wave-sp/1203/TO2b/stage

# TO2b (wave 1203): TO2 restaged with `runStub` restored

- Base: TO2's stage; all six bases still equal live (no drift). Cause of the refusal: TO2's copy of `🎭️stub/🟦️.ts` lost the exported `runStub` (TS2305 plus cascading TS7006/TS7031 in streaming, parent, jobs and reclaim tests). Fix: the stub file is now live's file with only the three-line stub-workspace block replaced by `writeStubWorkspaceFilesV1(directory, packages)` and its import. `runStub` is byte-identical to live, typed, no casts.
- Also fixed a race in my `⏱️bounded` test: after the kill, the process table lags (the 2nd test failed once at "descendant is gone"); the test now polls up to 3 s for the pid to vanish (3 runs, 3/3 pass).
- Typecheck (overlay `~/.l/3f08/boot-TO2b`, `landTypecheckV1` on the 6 staged files): passed, 20 files incl. 14 importers (all component-pass tests), 0 errors in them; 9 errors elsewhere not counted (not in touched files or importers).
- Tests (bun, nice 10): `⏱️bounded` 3 pass, `🧱️workspace` 3 pass (Cargo-lock oracle). The component-pass tests and the jobserver test need the runner envelope and capacity; not run. The staged files do not touch the Source revision reader ("Stale loaded Source revision reader"), which is SR1's.
- Queue: `TO2b ... K1d` inserted at the head after K1d lines (K1d/TC1 lines were already consumed).
- Overlay deleted, no process left.
