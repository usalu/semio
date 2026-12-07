ready to land: TG4, OV1b2, SW1, N4e (+ restaged dependents H448a12, ST1, D1, N4b3, FX18h) - caveat: N4e verdict test and SW1 cargo check not proven on this loaded host

# RS85 (12/06): rebuild OV1b and N4e, restage TG4/SW1 and dependents

## Sources of the rebuilt stages
- OV1b (`1206/RS85/OV1b`): the old stage dir was deleted. Closure files recovered exactly from later stages' base blobs and the FQ2 proof overlays. The edited land texts, json, schema and overlay ts were rewritten from the recovered tests, the OV1 session and result-OV1.md.
- OV1b2 (`1206/RS85/OV1b2`): copy of OV1b plus a fix. My clone helper did not preserve file mtimes, so the rust-root "inode kept" test failed. `landCloneSkippingV1` now calls `utimesSync(to, atime, mtime)`. The overlay ts was re-merged by hand onto the current tip, where live had dropped the guard and directory-clone code.
- N4e (`1206/RS85/N4e`, 14 files): reconstructed test-driven from result-N4.md and result-RS49.md. The receipt/replay module and verdict reader were rebuilt from the recovered tests.
- TG4, SW1, H448a12, ST1, D1, N4b3, FX18h: restaged in place by 3-way merge onto the current tip, with manual semantic merges where needed. TG4 also takes live's `machineRoot` in two `landTestsV1` calls. SW1 takes the 3-arg sandbox `abandoned` and `release(&path, spawn_command)`.

## Queue
Head of `T/🧰️scripts/H403/queue.txt` is now TG4, OV1b2, SW1, N4e. The runner had moved OV1b2/SW1/N4e to the tail after the crashed batches B132412 and B132920, and I moved them back. H448a12 and ST1 are after=OV1b2. D1 and N4b3 are after=N4e. Precheck (`conflicts.py queue.txt 400`) reports OK for TG4, OV1b2, SW1, N4e, H448a12, ST1, D1, N4b3 and FX18h. The queue is churning, so these may go stale again.

## Proofs
- OV1b2 via `proof-slot.sh RS85 repo stage test <OV1b2> -- rust-root, closure and overlay-update tests`: 15 pass, 0 fail (4 + 5 + 6). Took 1078 s.
- N4e verdict test: not completed. It was cancelled at 869 s waiting for host capacity (load about 79). Not proven.
- N4e batch-failing tests (progress typed refusals "exit code 101", invocation grant): not rerun.
- SW1 `repo stage cargo ... check` of `semio-framework-agent-sessions` and `-tests`: not completed. It was blocked on disk-free collection and capacity. Not proven.

## SW1 "Cargo workspace path escapes repository"
It matches the CW1e outside-checkout cargo path issue. result-CW1.md reproduces the same message (`Cargo workspace path escapes repository: ../cache/warm-0/kernel/Cargo.toml`) for an overlay outside the live root. CW1a, with CW1e folded in, should fix it. SW1's rust gate may stay red until CW1a lands.

## Gate-selection question
B132412 and B132920 crashed before any gate ran, with "Uncaptured implementation import refused: land/command (imported by land/image)". It is an infrastructure fault, not a verdict on these stages. Whether the land gates run the rust-root test is therefore unanswered. If OV1b2 lands, check that the gate ran `rust-root/tests`.

## Notes
- OV1b was in a batch and was not edited. OV1b2 supersedes it.
- The ticket stays open.
