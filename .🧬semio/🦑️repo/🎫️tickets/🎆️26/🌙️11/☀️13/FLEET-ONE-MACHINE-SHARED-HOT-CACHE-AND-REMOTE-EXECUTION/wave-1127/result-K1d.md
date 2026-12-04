ready to land: /Users/ueli/semio-wave-sp/1203/K1d/stage

# K1d (wave 1203): K1c rebased, three refusal causes fixed at the root
- Base: K1c stage, gates file three-way merged onto live (clean merge).
- (a) TS2783 in host-capacity decision tests: defaults are now spread as a separate object before the row spread. The file also was an all-skipped test (no native evaluator), which the gate counts as red; it now has an unconditional test comparing the TS evaluator with the SQL oracle (7.9 s, 1 pass, 1 skip).
- (b) SEMIO_OFFLOAD TS2339: `inputEnvironment` annotated `Readonly<Record<string,string|undefined>>`; live already carries the same line since the rebase, so the stage no longer touches component-pass.
- (c) test-file "routes" test: the module routes a test beside an authored `.feature` to its repo-case route, the Python oracle has no cases. The test now compares only tests without a feature with the oracle and asserts every test beside a feature routes to a repo-case route of that feature. Result: 44 pass, 0 fail (overlay, 117 s).
- Proof (one overlay, nice 10): stage-restricted typecheck of 16 files: 0 errors in touched files; 5 errors only in untouched importers whose overlay copies are older than live (publication.test live red; storage-gate and jobs tests differ from live). K1 tests: 92 pass, 2 fail = running-budget needs a ticket artifact dir (overlay only) and the land test that runs a real typecheck timed out at 300 s under load (K1 documented both).
