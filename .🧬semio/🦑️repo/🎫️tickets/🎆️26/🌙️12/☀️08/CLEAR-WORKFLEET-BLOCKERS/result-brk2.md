# Lane BRK2: Remaining Repair Crates After BRK

## Done
Nothing compiled or edited. No product or test file was changed.
- Waited for FLIGHT 74 LANDED (16:00). Started `test -p semio-s-artifact-flow-flow-mutations` at 15:57 from the flow workspace root; it sat in `[capacity] waiting ... not enough free memory (need 2112 MB, ~1000-1500 MB spare)` for ~35 min without compiling.
- FLIGHT 75 started 16:16 (no LANDED line yet), so per the brief I killed my own cargo (pids 53899, 53907) and deleted its log. No cargo of this lane is running.
- Analysis only: flow-flow-mutations' red tests come from `native()` in `flow/.../editor/🪆️composed-source/🧵️assembly/🧪️scene.rs` lending `with_original_work_loan(1, ...)` per turn; hypothesis (not run): the loan must equal the quoted step work (compare TLS: close ladder needed fuel 8 vs 1). No cap to be raised.

## Verified by
Nothing run to completion.

## Not done
All eight crates (flow-flow-mutations, procedural-2d-host, csv-io-registry, gisterrain-editor/-operations/-relocated-engine-tests, flow-brep-tests, wfc-engine-job) and the 5 random BRK green test runs. Resume after FLIGHT 75 LANDED and when memory admission allows (g1-server is memory-starved by other lanes' cargo).

closable:
(none)

## Update 18:10 (after FLIGHT 75 LANDED 16:49)
- flow-flow-mutations `test` run 1 (16:50-17:55): compiled ~270k log lines of dependencies, ended rc=3 with only `compiler broker refused admission: [admission-tempfail]` units (os-store-space, semio-mesh-io, ...): capacity, not a code verdict. Run 2 started 17:55 and is still queued ("Waiting for released memory"; log `🗑️generated/brk2/ffm2.log`, pid owner: this lane). No test result, no edit. Same state for all other crates: not started.
- Still closable: none.
closable:
(none)
