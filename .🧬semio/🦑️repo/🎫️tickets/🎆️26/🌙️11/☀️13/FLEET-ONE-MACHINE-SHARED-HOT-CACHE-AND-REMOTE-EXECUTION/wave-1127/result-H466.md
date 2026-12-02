# H466 (in progress, stacked on H457 stage)
Step 1 inventory: land policy `gates.workspaceBound` has 6 markers. Emitters: (1) "Exact Original workspace required" reset TS: aware (H332). (2) "exact managed workspace Source binding required": Go `ClassifyWorkspaceNamespace` (workspace-namespace): NOT aware (binding source = original node_modules endpoint). (3,4,6) "Bounded physical current reset intent", "Exact bounded recovery ancestry", "Physical same-volume recovery capsule": reset TS, all paths derive from `ownedWorkspaceOfV1` (maps frozen root to original): aware. (5) "must be a real directory, not a symbolic link": bootstrap authorizer ancestry (only the lane root's own descendants are lstat'd; lane root is a real directory): aware by construction, to be proven by test.
Step 2 DONE: Go `frozenWorkspaceOrigin` maps a snapshot root (receipt + digest from env) to the original; Go test table 6 rows + existing 16 pass (flattened overlay, nice 10).

## Result (H457 already landed; stage holds only H466 files, 8 files: 5 edited on fresh live bases, 3 new)
Marker table (Python oracle `📸️snapshot/🪧️markers/🧪️tests/🐍️.py` equals TS test and land policy `gates.workspaceBound`, 6 rows, all snapshot-aware now):
| marker | emitter | aware via |
|---|---|---|
| Exact Original workspace required | reset TS | ownedWorkspaceOfV1 (H332) |
| exact managed workspace Source binding required | Go workspace-namespace | NEW `frozenWorkspaceOrigin` (receipt + digest from env, snapshot root or below maps to the original; classification is of the original) |
| Bounded physical current reset intent / Exact bounded recovery ancestry / Physical same-volume recovery capsule | reset TS | all paths come from ownedWorkspaceOfV1 (original cache), proven by the frozen-root table test |
| must be a real directory, not a symbolic link | bootstrap authorizer ancestry | lane root is a real dir, `.cache`/`node_modules` links inside it are not authorizer sources; proven by a lane test with both ledger and plain read |
Flip: `commands.run` and `run-many` = `root` in `📸️snapshot/🔣️.json`; `digest` only with SEMIO_SOURCE_SNAPSHOT_MODE=digest, `off` unchanged.
Proof (overlay of live + stage, nice 10, one process each): new test "run on a frozen root": a live edit of a source file 250 ms into a running `run` child leaves both reads at the original, live keeps the edit, digest/live/args in env: pass. Snapshot tests 24/24 (due table updated), advance 18/18, manifest 6/6, markers 3/3. Go (flattened overlay): managed 9 + detached 7 + 1 + new frozen table 6 rows: pass. Stage-restricted tsc: 1 error, `native-build` `diagnostics` (not mine, live).
Frozen suite: 17 pass, 3 fail; the SAME 3 (4 on live under load) fail on live code: lock write-back x2, whole-closure verdict. Baseline, not from this stage.
Never ran: a real `repo run` in a frozen root (nx child with node_modules: the lane excludes node_modules/.cache, so the child finds no workspace links there; with the Go law fixed the namespace is classified from the original but nx still needs `node_modules` reachable: FIRST worker check `repo run <small target>` and read the first refusal), worker gate, `repo land check`, Windows.
