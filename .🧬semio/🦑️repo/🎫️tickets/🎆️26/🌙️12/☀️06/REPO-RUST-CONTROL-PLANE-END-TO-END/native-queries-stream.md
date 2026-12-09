# 🗂️ Native Queries Stream (2026-12-06)

## Why `repo show projects` fell back to bun
Traced with phase spans and temporary error prints (all removed):
1. The native route was entered (`graph.native-current-catalogue.ingress`) and passed aggregate and registry capture.
2. `WorkspaceImplementation::capture` failed with `RegistryError::Missing` (mapped to `Unsupported`, so the TS fallback ran). The missing file was the local inference conformance receipt `~/Library/Caches/semio/inference-conformance/<id>/<key>.json`. Its key is a digest of the TypeScript inferrer closure, so every edit to those sources (constant in the shared worktree) invalidates it, and only a bun run mints a new one. The native producer never mints receipts, so after a native seal the native readers could no longer prove an implementation digest.
3. Once that passed, the read in debug builds under load 11 took 5 s of the 8 s admitted duration (`policy` maximumMilliseconds) and ended `Cancelled` (deadline) and fell back as well. Release builds read in about 0.4 s.

## Fix (layer: source authority, per the authored stamp protocol)
The inference stamp protocol already states that a derived inferrer without a conformance stamp counts its files as content facts (`inferrerActiveV1`, `classification::project` accepts `null`). `CurrentSourceAuthority::capture` now follows it: a missing receipt (only `Missing`; any other receipt error still fails) yields `DerivedStamp.stamp = None`, `source_facts` passes `null`, and the digest is computed from the source rows. A generation sealed under the same condition is current; one sealed with receipts present reads as stale (stdout identical, the `stale` notice on stderr). Nothing is weakened for invalid or replaced receipts.
Files: `🔐️authority/📋️sources/🔖️receipts/🦀️.rs` (Option stamp), `🕰️generations/📖️documents/implementation.rs`, test `🔐️authority/📋️sources/🧪️tests/🦀️.rs` (ignored real-workspace test now also asserts an empty receipt directory gives unproven stamps and compares `Option`).

## Result (release build, load average 11 to 13 on 2 cpus, sealed generation 0 of 5332 projects)
- `repo show projects`: native, no bun, rc 0, 5332 lines, 1.1 to 1.5 s (TS: 6 to 15 s then exit 1). `show targets`: native, 18581 lines, 2.0 s.
- Output equality: the 5332 names are sorted and contain all 5329 names of the TypeScript `project-set` oracle (`🗑️generated/ts-project-set.json`) plus three crates created since the seal.
- Profile of one warm run (ms): implementation capture 124, custody store 985 (of which about 500 mount, lease and receipt checks, 457 generation read, 26 recheck), total 1153.
- The 200 ms target is NOT met. Remaining cost is in custody (image mapping and the three queued read grants about 0.5 s, the manifest schema validation 0.4 s, implementation source digest 0.12 s). Skipping any of them would weaken custody; a persistent read cache of the validated manifest keyed by the pointer digest is the next step.
- A first run after a rebuild or during heavy edits can still fall back to bun when a source recheck sees a changed file (shared live tree), by design.

## Not served natively, and exactly why
- `repo graph`, `repo graph --json|--file`, `repo show project <name>`: the Rust readers (`current_assembly::read`) require the manifest `assembly` receipt and the content-addressed `.graph` member stream. The native producer publishes no assembly, and its owner `node` is the intermediate project node (root, name, dependencies, namedInputs, raw project.json targets), not a graph project (`targets` keyed `project:target`, each with `execution`, as the graph schema and `reconstruct_rows` require). Producing it needs the TypeScript target normalization (`📥️inference/🧱️project-assembly`, 57 KB, executors, inputs, dependsOn, generators). The TypeScript reader on the same generation fails with `EPIPE`. I did not fabricate target semantics.
- `repo inputs <project:target>`: only the pinned route exists; the current route needs the same assembly.
- Next step: port the target normalization into the native producer, publish `assembly` (`projectFrames`, `registry`, `registrySource`, `namedInputs` from `🔣️policy.json`, edges sorted like `localeCompare`), then both routes light up without reader changes.

## Verification
- `cargo test -p semio-framework-repo-graph-registry --lib`: 8 passed, 3 ignored (real workspace). `cargo test -p semio-framework-repo-graph-generation-reader --lib`: 20 passed.
- Binaries: `repo` debug and release in the shared scratch target; nothing installed.

## Phase 2: native graph, show project, inputs (status)
- Native producer now normalizes targets (`neutral_target`, executor to execution) and builds the assembly (`assembly.rs`): `member` rows, `projectFrames`, sorted deduplicated `end` row, receipt with `registry` and `registrySource`. Schema-first: `Assembly.cargoScript` and `stamps-v2.json` in the producer schema, language-agnostic vectors in `🧪️tests/assembly-targets.json` taken from the TS `neutralBuildTargetV1`, plus an assembly-frames test. TS oracle: ticket file `graph-assembly-oracle.ts`.
- Warm path: manifest validation verdict is cached by manifest digest (`📖️documents/verdict.rs`, marker under `~/Library/Caches/semio/graph-manifest-verdicts`); a hit only parses. Saved about 255 ms of the 457 ms.
- Root cause why sealed generations carried no `assembly` (also for the TS-written generation): the repository's assembly is about 23 MB (5351 member rows with project documents about 11 MB plus 97k edges about 12 MB) and `maximumAssemblyBytes` was 16 MiB, so both TS and Rust correctly dropped it, and every `graph`/`show project` reader declined with `Unsupported`. Fix: raise `maximumAssemblyBytes` and the receipt `offset`/`length`/`bytes` maxima to 64 MiB in the shared generations schema (TS and Rust read the same file).
- `serve_fresh` swallowed custody-store errors and silently fell back to a native directory seal. It now reports the error and exits 1.
- Whole-graph stdout (`graph --json`, about 23 MB) still exceeds the worker `maximumOutputBytes` (16 MiB), so it stays on the TS path by design; `show project` (one frame, a few KB) is the native target. `inputs` still needs the pinned/current route; not done.
- Not reproduced: the one-off Bun fallback after a rebuild (mitigated by a retry on `Changed|Incomplete` and a decline mark `graph.native-current.declined`). TS `graph --json` EPIPE: unexplained; occurs on the TS fallback when writing the 23 MB document.
## Phase 2 results (release build, generation 5, 5357 projects, assembly 23 MB)
- Native, no bun: `graph --json` 3.7 s (29.9 MB), `show project <name> --graph-policy=current` 0.8 s, `show projects` 0.9 to 1.5 s, `show targets` 0.7 s (now unique plain target names like TS), `inputs <project:target> --graph-policy=current` (new current route, catalog `nativeGraphRequests` now lists `current-graph` for `inputs`).
- TS EPIPE root cause: the Rust assembly worker rejects the TS stream because the native producer wrote a different fragment `node` than TS (raw inference node with `targets: {}`) and prefixed target keys and owner targets with `project:`. TS uses the full project as node and plain target names. Fixed in `seal.rs`, `assembly.rs`, `🦀️.rs` and the authored `cases.json`. TS now reads the native generation and prints `show project` (diff against native: see below).
- A native read declines with `Changed` (and TS then runs) whenever the registry source or implementation sources changed since the seal, for example while other agents edit the shared tree: re-seal with `repo graph --graph-policy=fresh`, then the native read serves again. This is the one-off Bun fallback.
- Not done: lease-free read and implementation digest caching (item 3). Both are safety checks in custody (`request.rs`) and `CurrentSourceAuthority::capture`; changing them needs a verified build and review.
- The native producer still drops target `inputs` and claims `cache:false`, so `inputs` answers equal TS on the same generation but not TS on a TS-built generation until the producer ports input inference.
- Tests: producer 14 passed, generation reader 23 passed (the receipt-capacity corpus case now uses 64 MiB + 1).
