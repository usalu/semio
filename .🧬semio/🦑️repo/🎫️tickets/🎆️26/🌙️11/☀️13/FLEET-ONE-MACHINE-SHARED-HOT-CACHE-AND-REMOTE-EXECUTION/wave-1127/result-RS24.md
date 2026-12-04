ready to land: /Users/ueli/semio-wave-sp/1203/SA1/stage

RS24 (12/04): SA1c restaged as SA1d onto N3c (queue line 31 edited in place, no other `after` named SA1c).
- Help fixture `...operations/tests/fixtures/help/json` is a hand-kept snapshot (imported by the help test, no generator or update flag), so both conflict hunks were hand-resolved: N3c's `stage test|typecheck` lines plus SA1's two-line `limits [... cargo-selection ...]` entry, in en and de; the options-table order (--all, --strict, --json) was fixed after the test showed the merge reordered it.
- `operations/catalog.json` also had an old N3b base (b7150a4d): clean 3-way merge. scoping fixture base already equalled N3c's tree.
- Bases of those two files and the help fixture are now N3c's tree bytes (fc18d91f, 8a658e19). Other bases are live (native-build, launcher, schema: stale vs live, merge clean at land).
- Proof (overlay N3c + SA1d, nice 15): operations tests 20/20, help-offline 1/1, cargo-selection 2/2, preflight 5/5, mounted 1/1; stage-restricted tsc shows only errors in files outside SA1 (missing generated schema in overlay). Precheck prints `SA1d OK`.
- Overlay and scratch merge files deleted.
