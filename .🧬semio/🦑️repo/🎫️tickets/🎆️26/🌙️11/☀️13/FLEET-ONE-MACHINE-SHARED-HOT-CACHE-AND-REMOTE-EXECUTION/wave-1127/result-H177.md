ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H177/stage-1 (module `B/🦀️rust-change`, 12 new files, nothing existing touched; gate check pending (train); land order: 1. stage-1 alone, 2. stage-2 after H124/stage-C, H169/stage and H133/stage-sweep with `--rebase`, 3. stage-3b after H172 s1..s4). Design and measurements: `design-H177-rust-change.md`.

# Result H177: atomic Rust changes as an extension of `repo land`

B = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`, SP = `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad`, T/W as in the rules.

## Stages

| stage | files | content | needs |
|---|---|---|---|
| `SP/H177/stage-1` | 12 new | module `B/🦀️rust-change`: policy + schema, texts en/de, `🔭️surface` (items, changed names, taint, mentions), main (graph, closure, classify, propagate, scope, plan, verdict), `🚦️gate` (orchestration, fleet port, local fallback, board baseline), `🛡️guard` (interface digest, shared rule, hold decision, held record), `⌨️command` (dependents query), tests + fixture + Python oracle | nothing |
| `SP/H177/stage-2` | 4 (3 changed live, 1 new test) | `landRustV1` delegates to the gate (request carries root, changeset, language, notice), `repo fleet broken dependents|held`, usage text, wiring test | stage-1; after H124/stage-C, H169/stage, H133/stage-sweep (`git merge-file` against each: 0 conflicts), land with `--rebase` |
| `SP/H177/stage-3b` | 4 changed (worker, policy, schema, plus my gate file without the type cast stage-1 needs) | gate kind `cargo` for the checkout-test worker (`cargo check --tests`, answers errors per crate), schema enum, overlay type | H172 s1..s4 live (bases are their outputs); I merged my hunks onto them (one conflict resolved by hand); on live the same hunks conflict with H159/H167/H128 |

Behaviour without stage-3b: the fleet port answers `unavailable` (the worker refuses an unknown gate kind), every group runs here in the overlay with a notice, as `landRustV1` did before, but now with the dependents scope.

(Details of what each part does are in the design file §1 to §4; this file keeps proof and limits.)

## Proof

### Proven on idle workers (production remote test port, proof overlay of the stages, g1-m15, 21:08)
- stage-1 tests `🦀️rust-change/🧪️tests/🟦️.ts`: **17 pass / 0 fail**. Observed: reverse-dependency table equals the fixture and the Python oracle (`🐍️oracle.py`, also jobs, decisions, shared rule, simple changed-name rows); `cargo metadata` (third party) lists the same dependencies as the manifest index; **real cargo as oracle for scope soundness**: for 8 edits of a synthetic workspace (body-only, private item, rename, new field, signature change, manifest, test file, rename + touched re-exporter) the crates `cargo check --tests` reports broken are a subset of the scope, and exactly the expected ones (rename: mid, top, tester; signature: mid, top; the rest none); gate orchestration with a fake fleet (touched first, fan-out peak 2 under limit 2, rename refused naming mid/top/tester, touched failure stops the dependents, unavailable falls back here with notice, cancel, suites only on request and after a pass, board baseline marks pre-existing failures), fleet port with a fake offload (delta by digest, gate kind cargo, unavailable on disabled/phase/local/fault), guard digest and decision/shared tables, held record IO and refusal publication, command output en/de.
- stage-2 wiring test `🧪️tests/🚉️land/🟦️.ts`: **2 pass / 0 fail** (gate hands root, overlay, changeset, language, crates to the Rust gate and an unverified answer never counts as passed; `repo fleet broken dependents` answers through the Rust command).
- Measurement (real 4,512-crate workspace on a worker under load, one test run): manifest graph 8.1 s; reverse closure 3 ms; changed-name propagation 267 ms for a name of `semio-framework-hash` (475 direct dependents, 475 sources read, none mention it), 661 ms for `Value` of `semio-framework-value` (3,339 crates read, 48 affected), 50 ms for `Value` of the derive crate, 1 ms for a fem artifact; scope of the hash crate change 14 ms (callers, 0 dependents). So the blast radius answers in seconds and the syntactic index is chosen. rustdoc JSON was not run (not measured; reasons in design §2).

### Typecheck
The real land typecheck (H155 window, budget-table mutex held, table verified byte-identical afterwards) on stage-1 + stage-2 in the overlay of live: first run 17 errors, second 2, **third run passes (g1-m15, 21:30)**, all of them in my test file (typing of JSON fixtures and tuples), fixed by casts and typed maps. The test file changed after the last unit run only by those casts (17/0 ran on the version before the last two casts).

### Never ran
- The cargo gate path end to end on the fleet (stage-3b not live; the worker refuses the kind `cargo` today, so groups fall back to local runs): **pending (fleet gate)**. The scope logic and the verdict were proven against real cargo on a synthetic workspace, not against the real 4,512 crates (the real run would use up to 400 crates per landing).
- `repo land check` of any stage (train). Stage-3b was only syntax-checked and 3-way merged onto the H172 outputs.
- Windows.

## Measured episodes and the guard decision
See design §0 and §3: 556 raw Rust edit bursts in 3.65 days (216 one file, 320 multi-file one crate, 20 multi-crate); 26 touch a crate with >= 20 direct dependents. Broken-crate episodes themselves cannot be counted (no board exists, no history). The guard (hold in the replica) is **not staged**: it needs a batch marker and buffered apply in the replica and a durable pending store, which is not contained. Staged and tested: interface digest, shared rule (threshold 20 direct dependents), decision table, held record, the gate it would call. Interface digest definition and the H171 relation: design §3.1.

## Step 4 (board)
Staged: refusal rows (`held.json`: author machine, lane, crate, failing dependents with first error), written by the land Rust gate, removed on a passing retry, read by `repo fleet broken held`. Not staged: the lines inside `repo fleet status --section broken` (files owned by queued stages of H109/H124-B/H133/H167; three edits listed in design §4). Note: `repo land check` also publishes (rows expire after 4 h).

## Other facts for the train
- Land order: stage-1; then H124/stage-C, H169/stage, H133/stage-sweep; then stage-2 with `--rebase` (merge-file clean against all four); then H172 s1..s4; then stage-3b.
- `repo affected --dependents` spelling is not wired (catalogue, help snapshot owned by H91/H100/H165/H169); `repo fleet broken dependents <crate|file>` works with stage-2.
- Mutex incident 20:50: one of the table rows was mine (proof-tc/tc-aa344d7d87 first run); removed; later runs use `T/🧰️scripts/H177/tc-locked.sh` (budget-table mutex, `cmp` of the table afterwards).

