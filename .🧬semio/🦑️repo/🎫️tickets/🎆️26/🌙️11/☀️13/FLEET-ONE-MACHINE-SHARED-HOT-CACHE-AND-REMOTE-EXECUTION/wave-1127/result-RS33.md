restaged: N5e->N5f, RM1g->RM1h, SC2s1->SC2s1b; N6b->N6c (chain rebase); L11g->L11h (restaged 02:01, then picked into B021118 02:11; not touched since)

# RS33 restage (12/05)
- L11g -> L11h: driver-stages merged by hand: live's `runContainedComponentPassV1`/`withCargoInputs(control)`/`requests(control)` kept, stage's `phased(jobPhases=>...)` wrapper and `jobPhases` option added around it. Edit was done 02:01, before the 02:11 pick (in-flight check was clean then). No proof run (coordinator's notice came after); B021118 gate is the proof.
- N5e -> N5f: offload file merged: live's `fleetStoreRefusedV1` memo + `transport` (probe takes it) + `onWriteRefused`; stage's breaker gate/`leave(...)`/pre-submission clock/spans. 507 memo write dropped (live's callback owns it), `uploading&&!full` breaker accounting kept. The 3 other bases that drifted (policy, schema, unit-cache store) were 3-way rebased onto live too.
- N6b -> N6c: its offload base was N5e's old tree; rebased onto N5f's tree (cause-memo lines follow the new store-refusal line). N5f is in its `after`.
- RM1g -> RM1h: caching policy.json = live minus the `semio-framework-repo-mcp` unit limit (live raised cli limits and added test entries, kept); 6 other drifted files 3-way rebased onto live.
- SC2s1 -> SC2s1b: `📌️read` docstring = stage's text + live's root-mode paragraph; live's `receipt.mode=="digest"` guard kept. SC2s2 `after` renamed.
- Queue: renamed ids and `after` columns (US1b, A1Rb, RT1d, SC2s2 follow). Precheck OK for all of mine.
- Proof: `repo stage typecheck` (nice 15, transpiler cache off): N5f 0 errors in the offload file, 9 in other test files (live test fetch typing `preconnect`, `expect(string)` overloads; not touched); SC2s1b 2 errors in two test files not touched by the merge. `repo stage test` N5f: breaker-deadline 2 pass, cache-health 4 pass. No Rust touched. Overlays st-SC2-*, st-N5-* deleted.
- Precheck now also flags FR1c, H481d, SR2e, H440g, N7d (peer/batch churn, not mine; F2* held).
