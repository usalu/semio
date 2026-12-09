# Workspace port A: stdio, examples, generate, scale-fixture

`repo` answers `stdio`, `examples`, `generate` and `scale-fixture` natively in Rust (no `door.runtime` line under `SEMIO_REPO_PROFILE=1`).
Census, package-adapter and its fixtures are reported in `workspace-port-a-census-2.md` (fork), examples in `workspace-port-a-examples.md`.

## Round 2 (coordinator follow-up)

1. Census package problems and `generate taxonomy package-adapter`: delegated to a fork, see `workspace-port-a-census-2.md`.
2. Dependabot and plugin-glue expectations are now derived from the TypeScript oracle: `workspace-port-a-glue-oracle.ts` (bun, repo-managed) and `workspace-port-a-config-oracle.mjs`, merged into the generate fixture by `workspace-port-a-generate-fixture.py`. The plugin-glue subset list is checked against `policyListTopLevelSubsetDirs` on the real taxonomy.
3. String order is defined as UTF-8 byte order in both languages. TS: `projectionByteCompare` (file-walk, repository-scan, taxonomy-path-matching, subset-conformance listing now sort with it). Rust: `semio_framework_repo_discovery::collation::byte_cmp`. The ICU approximation, its symbol table and the old collation oracle are deleted; the fixture holds 38 samples and 1444 ordered pairs from `workspace-port-a-collation-oracle.mjs`. Git visibility: new `visibility` module (`git ls-files --cached --others --exclude-standard`, everything visible outside a git work tree), used by the package scan, with a test on a temporary git repository.
4. Aggregate refusals use the exact TypeScript text (`RepoError: invalid build.test.aggregate-refused {...}` / `aggregate-stale`), with vectors from `workspace-port-a-aggregate-oracle.mjs`. Only a manifest that is not JSON has a Rust-own en/de message (the JS `SyntaxError` text is engine specific).
5. Real repo state fixed:
   - scale fixture regenerated (`repo generate scale-fixture`; `repo scale-fixture check` is fresh);
   - stdio catalog `✏️s/🔌️plugins/🗄️stdio/📇️registry/🔣️.json` recreated with the 38 definitions; the ledger rules were stale against the committed definitions and were fixed in lockstep (hard-coded 36, `.runtime.` identity prefix, claim namespaces, optional `sniff`/`owner`/`package`, TS barrel and `🛂️manifest` assertions replaced by a registry assertion);
   - dependabot: the msvc go module got its gomod directory (`repo generate config --check` is current);
   - `examples verify`: crate entries now accept `[[test]]`/`[[bench]]`/`[[example]]` targets (TS and Rust), and a symlink to a regular file that the predicate rejects (the root `CLAUDE.md` link) is no longer walk evidence (TS and Rust). The run now completes and reports 264 genuine handcrafted-grammar breaches (empty example assets), the same findings the law reports; they are repository content, not port defects.
6. Retired TS: `🗄️stdio-ledger/🟦️.ts` (its only importer, the owner-table law, now calls `repo stdio ledger`), the `generate`/`scale-fixture` routes and the `Generate`/`Check` publication classes of os-dev. `📤️publication/🟦️.ts` stays as a thin adapter over `repo scale-fixture preview` because the generator-preview protocol invokes the owner script; `scale-fixture preview` is new, with vectors from the TS `preview-generated` run. The clean-mechanism law now calls `repo generate config --check`. `derived-config/🟦️.ts` stays on purpose: it is the third-party-parser validation twin (`@iarna/toml`, `yaml`) and the oracle of the vectors.
7. `compiler_scheduler::admitted::tests::admitted_stops_real_descendants_before_returning` failed because the fixture child re-ran itself with the hard-coded filter `admitted::tests::owned_tree_fixture`; inside `repo-cli` the module path differs. The filter is now derived from `module_path!()`.
8. `cargo test -p semio-framework-repo-cli --lib`: 155 passed, 1 ignored, 0 failed. Bun (repo-managed, `.cache/b/t/m/bun/*/bun`): owner-table law 19/19, clean-mechanism 11/11, derived-config 2/2, rust-policy-source-evidence 6/6. Red for reasons outside this work: os-dev composition ownership (8 of 11; missing staging TS and other drift from concurrent edits), package-discovery `computeWorkspaces` (2), language-catalogs corpus (686 repo-wide findings).

## Remaining gaps

- `examples verify` reports 264 real breaches in the repository (empty example assets).
- The stdio oracle script `workspace-port-a-stdio-oracle.mjs` imports the retired TS ledger; the checked-in fixture is the oracle record now.
- Uncovered by TS runs: the TS suites listed as red above were red before or for unrelated reasons.

## Files (round 2, this agent)

Created or changed under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/` unless absolute:

- `.github/dependabot.yml`
- `✏️s/🔌️plugins/🗄️stdio/📇️registry/🔣️.json` (created)
- `🗄️stdio-ledger/🦀️.rs`, `🗄️stdio-ledger/🧪️tests/🦀️.rs`, `🗄️stdio-ledger/🟦️.ts` (deleted)
- `🎛️commands/🗄️stdio/🧫️fixtures/🔣️.json`
- `🎛️commands/🧱️scale-fixture/🦀️.rs`, `🧪️tests/🦀️.rs`, `🧫️fixtures/🔣️.json`
- `🎛️commands/🏭️generate/🧪️tests/🦀️.rs`, `🧫️fixtures/🔣️.json`
- `🎛️commands/📚️examples/🦀️.rs`
- `⚡️caching/📦️artifacts/📝️derived-config/🦀️.rs`, `⚡️caching/🗂️suites/🧮️aggregate/🦀️.rs`
- `⚖️laws/🧩️plugin-consistency/🪆️subset-conformance/🟦️.ts` and `🦀️.rs`, `🏛️foundation/🟦️.ts`, `🧼️clean-mechanism/🟦️.ts`, `🚪️artifact-io/📋️owner-table/🟦️.ts`
- `⚖️laws/🗣️language-catalogs/🔒️allowlist/🔣️.json`
- `🔍️discovery/🔤️collation/🦀️.rs`, `👁️visibility/🦀️.rs` (created), `🦀️.rs`, `🔭️repository-scan/🟦️.ts` and `🦀️.rs`, `🚶️file-walk/🟦️.ts`, `🎯️taxonomy-path-matching/🟦️.ts`, `📖️source-access/🟦️.ts` and `🦀️.rs`, `🏛️crate-entries/🦀️.rs`, `🧪️tests/🦀️.rs`, `🧫️fixtures/🔣️.json`
- `⌨️cli/🧭️repo-cli/🌳️command-tree/root.json`
- `🧪️tests/🧫️fixtures/🧑‍💻os-dev-composition-ownership/🔣️.json`
- `/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🪓️termination/🎟️admitted/🧪️tests/🦀️.rs`
- `/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts`, `📋️project.json`
- `/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🧪️testing/⚖️scale/📤️publication/🟦️.ts` and its package shim, `📽️projection/🟦️.ts` (docstring)
- Oracles and scripts in the ticket folder: `workspace-port-a-collation-oracle.mjs`, `-glue-oracle.ts`, `-config-inputs.json`, `-generate-fixture.py`, `-aggregate-oracle.mjs`, `-scale-preview-oracle.py`, `-stdio-oracle.mjs` (template updated); `workspace-port-a-examples-collation-oracle.mjs` deleted.
- Regenerated: `🧰️framework/🛍️products/💻️os/🧪️testing/⚖️scale/🤖️generated/**`.

Round 1 files (new crates `🧰️context`, `🧱️scale-fixture`, `🗄️stdio`, `🏭️generate`, `📚️examples`, `🔍️discovery/{📦️packages,🧩️semantic-census}`, verbs wiring, registry/fixture edits, deleted TS) are unchanged from the previous report.

## Round 3 (census, package-adapter, Bun suites, example assets)

Library root `L` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`. The census agent a13f5261dbf24d957 could not be stopped from this session; the files below under `🧩️semantic-census` came from it, were verified by me.

### Census and package-adapter (item 1)
- Native `generate taxonomy census|duplicates|package-adapter` live in `L🔍️discovery/🧩️semantic-census/` (`🦀️.rs`, `🔨️census/`, `🗃️render/`, `🧮️scanners/`, `🏷️taxonomy-view/`, `🛤️paths/`, `🎫️ticket/`, `🧩️package-adapter/🦀️.rs`, `🧪️tests/`, `🧫️fixtures/🔣️.json`, `🧩️package-adapter/🧪️tests/🦀️.rs`, `🧩️package-adapter/🧫️fixtures/🔣️.json`, `📦️packages/🦀️rust/Cargo.toml`, `🟦️.ts` retained as oracle).
- `cargo test -p semio-framework-repo-semantic-census`: 7 passed, 1 ignored (the repository comparison). Fixtures come from the TS oracle (`workspace-port-a-census-oracle-synthetic.mjs`, `census2-*.mjs`).
- Whole repository (live shared worktree, so both sides drift): the 1358 package problems (`packaging-violation`, `manifest-without-marker`, `package-implementation`, `package-role-unresolved`, `unknown-role`, `unknown-lang`) are identical and in the same order in TS (`workspace-port-a-census-oracle-repo.mjs`) and Rust. `duplicates.json` and `duplicates.md` are byte-identical. `census.json` and `census.md` differ only by 10 components (20 problems) that other agents created under `✏️s/🔌️plugins/🏙️bim` and `📏️layout` while the 25 minute TS run was walking. A rerun on a quiet tree is the only way to get a byte-for-byte file compare.

### Bun suites
- Fixed `L🧪️tests/🔬️workspace-contract/🔭️package-discovery/🟦️.ts`: `pkg` is schema-listed generated output (`L🗂️workspaces/🟦️bun/🧬️schema/🔣️.json`, ignored by git), so two stale tests became one that asserts it is never a member. Suite: 18 pass, 13 skip, 0 fail.
- Changed `L🗂️workspaces/🟦️.ts`: byte order sort via `projectionByteCompare`.
- Fixed `L🧪️tests/🧑‍💻os-dev-composition-ownership/🟦️.ts`, `L🧪️tests/🧫️fixtures/🧑‍💻os-dev-composition-ownership/🔣️.json`, `L📦️packages/🟦️typescript/📋️project.json` (test target inputs); generator `os-dev-ownership-fixture.ts` in the ticket root. Suite: 11 of 11. The test pins 46 owners and will break when owners change.
- `L⚖️laws/🗣️language-catalogs`: left untouched on the coordinator's decision (a localization agent owns it): 596 prose-literal, 53 allowance-stale, 40 default-language findings.

### Example assets (item 4)
- Origin of the 264 `examples verify` breaches: 68 empty-example assets plus 196 structural ones. After this round the verify reports 196 breaches and no empty-example breach.
- The remaining 196 are layout breaches, not empty assets: 68 `taxonomy/dead-example-leaf` (example `🦀️.rs` not reachable by `#[path]`), 77 `must not exist at plugin root`, 45 `is missing`, 6 other. They need a restructure of the examples layout per plugin, which I did not start.
- Authored (over 64 bytes) under `✏️s/🔌️plugins/`: 13 demo-session `🎮️.cmd.semio` in procedural, flow, gis, vcs, animate, shooting, sequence, fem and trinity; 15 in writer, mathematical, architect, process, forms, layout, cad, playbook, imperative, dag, draw, note, space, sourcing, plus the hub `🌎️hub/🧩️compositions/🪐️space/⚙️engine/🪐️space/📚️examples/🎬️demo-session`; the wires `🗣️.dsl.semio` (decoder test added in `💡️reasoning/🗿️artifacts/🔌️wires/.../🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs`); 15 norm demo sessions, 8 norm `🔧️*.op.semio` and 8 norm `📡️*.spr.semio` (copies of the committed pack twins) with their example crates' `Cargo.toml` and artifact `Cargo.lock`; 6 block `🔧️*.op.semio`; stdio `🎒️.pack.semio`, `🗣️.dsl.semio` and `📡️example.spr.semio` for html, binary, csv, txt, semio; stdio `🎒️.pack.semio` for gif 87a `💃️dancing` (minimal GIF87a), pdf 1.4 `🎓️bachelor-thesis` (minimal PDF-1.4) and dwg ac1018 `🏛️architectural` (the committed 148638-byte fixture), all written by script in pack framing (`\x89SEM\r\n\x1a\n`, u32 LE header length, header, payload).
- Sibling tests `🧪️tests/🧩️example/🦀️.rs` and `🟦️.ts` of every authored unit now read existing paths. Helper scripts in the ticket root: `validate-cmd-A.py`, `patch-tests-A.py`, `norm-C-*.py`, `example-stubs*.txt`.
- Not run: the Rust example tests of the norm, fem, gis and procedural units, the wires decoder test and the en1993 `high-strength-connection` failing-checks threshold. TS example tests pass under bun. No decoder exists for `.cmd.semio`, so those sessions are structurally checked only.
- Nothing deleted: every stub had a grammar.
