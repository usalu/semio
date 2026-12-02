ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H334/stage (709 files, 667 bases, all bases equal live at 05:3x) — gate check pending (train). Land after H288/stage-observed, then regenerate (see "Regenerate").

# H334 (F3): merge the bim unit-test binaries

## Result
- Before: 255 carved member crates = 255 unit-test binaries (none had test = false) + 4 viewer [[test]] binaries = 259, each linking the same ~1100-unit closure. Only 36 reached any test.
- After: 14 test hosts + 5 crates that keep a unit-test binary (gestures, viewer, model-graph families, snapshot, inferences tests-5) = 19 binaries; 250 crates get test = false. Hosts carry 1038 test functions (1050 before, 2 shared helper files are mounted once more in a host); 18 pinned test files (~27 tests) stay with their owners (see Open).
- Closure links once per host instead of once per crate: 259 -> 19 (-93 %).

## Proof (worker none free; local, nice 10, load 25-55, one cargo at a time, APFS-clone overlay ~/.l/h334 of live + stage, SEMIO_WORKSPACE_ROOT=overlay, H309/H304 landed)
- `repo cargo --store=shared --configuration=prototype -- check --tests --keep-going --jobs 2 -p semio-s-artifact-bim-model-test-host-{1..14}`: exit 0, 54 min (3421 s), 0 errors, peak RSS of the cargo orchestrator 1.2 GB (all host and crate units re-checked).
- Host 1 alone: exit 0 in 2224 s (37 min; features differ from the combined run, so every unit was re-checked); orchestrator max RSS 0.98 GB; rustc unit memory grant for the host unit grew to 1823 MB (earlier 13-host layout, same host). Per-host solo runs of 2..14 were stopped: each is ~37 min under this load. The combined run is the proof for all hosts.
- Earlier fix loop (all on the same overlay): run 1 92 errors in 8 hosts, run 2 13 errors in 2 hosts, run 3 clean. Causes fixed in the generator: owner module re-exports for modules the owner does not declare, `crate::` paths of moved tests retargeted to the owner crate, child files of moved tests, tests that reference other mounted test modules packed into one host, name clash of integration test modules (now integration_<name>), 18 files pinned.
- bun tests of the generator: 39/39 (corpus + schema + independent Python line-scanner oracle + tree-sitter Rust grammar cross-check + in-memory workspace conversion + pin list schema). Run on the clone overlay.
- Bases of the stage checked against live before and after the proofs: 0 of 667 changed.
- Before/after link memory for one representative crate: NOT measured. A cold `check --tests` of one crate in the pristine tree costs the same ~37 min, and `check` does not link. Recorded unit grants: window crates 1763 MB (H266), mut-any-56 predicted 1466 MB (H184), host-1 1823 MB.

## What the stage contains (generator, schema, outputs produced by it)
- New module 🏗️authoring/📦️crate-tree/🏠️test-host (+ 🏗️workspace/🟦️.ts, 🔣️.json pin list with reasons, 🧬️schema, 🧪️tests): finds cfg(test) and cfg(any(test, ..)) file mounts in every reachable file of every crate, removes them with emptied namespaces, packs by path family at 80 % of the hard crate budget (25 files / 209 715 B / 3200 lines), writes host crates (union of owner dependencies, extern crates, nest), retargets crate::/top-level super paths of moved files to the owner crate (child files too), rebases CARGO_MANIFEST_DIR and fixture paths, folds [[test]] targets into hosts, sets test = false where no test is reachable, updates workspace members, Cargo.lock and 📋️build-owners.json.
- 304 moved test files edited only in paths; 255 manifests; 14 host crates; owner nests; workspace Cargo.toml/lock; build owners rows.

## Regenerate on live (after H288/stage-observed lands)
The conversion is a function of the live tree: run it again with root = the model directory and the pin list, then `repo land checkout` the changed files (script: MY/H334/dump.ts + registry.py + assemble.py). H288/stage-observed's 219 bim manifest edits are subsumed (this stage writes test = false itself); drop them there.

## Open
1. 18 test files stay in 5 crates (27 tests). They need visibility edits of production code (private kit modules, private macros, private functions and imports reached through super), or a rewrite; the pin list names each with its reason. Choosing the exposure per item by hand was not done blind.
2. `repo test-file` for a Rust file/module: NOT done. Design: the hosts' mirrors already map every test file to a host package and module path; a route mode "cargo" would run `repo cargo ... test -p <host> --lib -- <module>::`.
3. Per-host solo timings and a pristine before/after link measurement need a worker with headroom (each cold unit set is ~37 min here).
4. 📝️render carriesTests (H116) is untouched; regenerating manifests with the old generator would drop test = false.
5. The oracle registry 🔮️oracles still names the former test crates as subjects.
