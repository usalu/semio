ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H161/stage-1 (gate check pending (train); proven green on idle workers via proof overlay, see Proof)

# Result H161: root-dependent unit-cache keys

## Reproduction (idle worker g1-m12 / g1-m11, real runner, live files)
- cross-root: registry crate gives 3 fleet keys under 3 roots (expected 1); metadata: second workspace a = miss, expected local-hit.
- Diagnostic copy of both tests with ONE Cargo unit hash for all roots/workspaces (everything else unchanged: three roots, other homes, other Cargo homes, other lanes, other workspace names, extra members, other -C metadata): cross-root 2/2 pass, metadata 4/4 pass (g1-m01).

## Ingredient diff (root, workspace name, home, Cargo home, lane, member set, -C metadata, remap prefix, registry source path, OUT_DIR, dep-info paths)
Not in the key: all of them are replaced by portable tokens (portableTextV1) or removed (metadata, out-dir, -L dependency, extern path -> digest). The ONLY differing ingredient is `cargo` = `-C extra-filename` (Cargo's unit hash): the two fixtures invented a different Cargo hash per root/workspace. Component diff (unitKeyComponentsV1 digests): toolchain, source, determinism, platform, roots, extern:*, env:*, args.* equal; `cargo` differs.

## Decision per ingredient
- extra-filename (Cargo hash): legitimate input. It is embedded in the output (CrateRoot extra_filename, dependency lookup by file name) so two Cargo hashes give two outputs; H55 keyed it on purpose (determinism rule cargo-identity-keyed, version 2) so a second origin is not refused as diverged. Cargo derives the hash from the unit (package id relative to the workspace, features, profile, deps), not from root or workspace name (cargo experiment: see Proof, x). The two tests were older than H55 and encoded the opposite contract with an invented per-root hash. Test fixtures now model Cargo (one hash per unit) and the contract is asserted both ways (same hash: equal key under any root; other hash: other key).
- A redesign to compile with a canonical extra-filename was rejected: rustc records the extra-filename of dependencies and finds transitive dependencies by that file name, so the canonical name would have to exist next to Cargo's, and a slot-level canonical suffix collides for one slot built twice with different dependencies.
- env RUSTC_WRAPPER / RUSTC_WORKSPACE_WRAPPER in BUILD-SCRIPT run keys: noise (measured below), removed from the key (schema buildScript.environmentNames; toolIdentity set). A wrapper only launches the compiler a script probes; set/empty/absent depends on the launch path (the unit cache is the wrapper of one launch and none of another).

## Fix
- 🧬️schema/🔣️.json: RUSTC_WRAPPER and RUSTC_WORKSPACE_WRAPPER leave buildScript.environmentNames; 🔏️key/🟦️.ts: TOOL_NAMES_V1 and docstring follow. Key record is schema-first (policy in the schema, the Python oracle reads the policy). Compile keys unchanged (the names were never in key.environmentNames), determinism version unchanged.
- Tests: 🆔️metadata (Cargo unit identity shared by the workspaces, plus a test that another identity is another entry, own file names, first workspace still hits), 🌍️cross-root (roots share the Cargo hash; plus another-hash-other-key test), 🧳️portable (wrapper set/empty/absent is one build key).
- New language-agnostic fixture test in 🌍️cross-root: 🔣️.json (3 machines: other roots, workspace names, Cargo homes inside and outside the checkout, rustup homes; 3 units: workspace crate, registry crate, crate with generated source; 7 variants) + 🐍️.py independent oracle (hashlib, own root derivation and tokenisation). Asserts: key byte-identical on every machine; equals Python; every unit and variant (source, toolchain, Cargo identity, extern content, flag, environment value, source file) is a distinct key.

## Key-space reset
Compile keys: no change, no reset. Build-script run keys: every run key whose environment carried RUSTC_WRAPPER/RUSTC_WORKSPACE_WRAPPER changes once (old entries age out by GC, no compat). Refill: one miss wave of build-script runs (proc-macro2, serde, anyhow, thiserror, ... about 100 runs on this machine per day of lanes), no compile unit is invalidated.

## Live evidence (read-only, this machine's lookups.jsonl + lookups.1.jsonl: 4512 lookups 2026-11-28 02:01-16:12; 3925 miss, 381 fleet-hit, 306 local-hit; hit rate 15.2 %)
Method: group by (crate, slot); a miss counts as "same unit, other key" when an earlier row of the same slot has equal components except the named ones.
- cargo and/or roots only (root/workspace-dependent ingredients): 9 of 3925 misses (0.23 %). roots alone: 8 (0.21 %): host proc-macros (wasmtime_internal_component_macro, wit_bindgen_rust_macro, witx, wiggle_macro) built with other Cargo hashes (host dep with and without --target); the checkout root, workspace name and Cargo home are NOT a cause.
- env:RUSTC_WRAPPER (build-script runs): 107 of 3925 misses (2.7 %), the largest avoidable class; with DEBUG: 114 (2.9 %).
- Rest of the multi-key slots: extern chains (938 slots) and source changes (126): legitimate cascades of edits.
Expected hit-rate gain: about +2.4 percentage points (15.2 % to 17.6 %) from the wrapper fix, +0.2 from nothing else (root independence already holds). Upper bounds; one machine, 14 h; worker-side lookup logs are not centrally readable.

## Proof (idle workers, proof overlay, BUN_RUNTIME_TRANSPILER_CACHE_PATH=0)
- 🆔️metadata: 5 pass (g1-m10). 🌍️cross-root incl. the new fixture + Python oracle test: 4 pass (g1-m12). 🧳️portable with the staged key module and schema (RUSTC_WRAPPER change): 43 pass (g1-m13).
- NOT proven: that real Cargo's hash is independent of root/workspace name (the planned cargo experiment never got a worker; the claim rests on Cargo's design, and on the live data where roots alone differed in 0 slots). If real Cargo did vary it, the remaining lever is the canonical extra-filename redesign rejected above.
- Secondary items (a) package-manager neutrality, (b) oracle seam, (c) product questions: not started (context spent on the main finding).
- Proof folder and generated folder deleted; slot-2 released.
