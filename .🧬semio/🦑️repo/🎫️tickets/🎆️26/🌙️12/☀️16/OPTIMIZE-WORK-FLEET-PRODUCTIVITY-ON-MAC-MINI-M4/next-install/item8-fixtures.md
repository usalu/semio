# Item 8: tests never write tracked fixtures (explicit update mode)

Built and tested only in the clone's real `🧰️framework`. Nothing landed in the live tree (see "Incident" for the forks' symlink writes, all reverted).

## 1. Evidence: which tests regenerated the 35 fixtures

**None.** The heuristic "test fixture regenerated" class in `item2-evidence.tsv` was wrong for all 35 rows. The journal shows the same pattern for every row: version A (newer, authored days earlier), then B (a stale mass revert by another machine back to older content), then the evidence write putting A back. So each write *repaired* a stale revert. It did not regress a fixture.

- **g1-m02, 16 rows (12-19 18:44 to 12-20 00:23).** These were written by the agent script `stale-burst-guard.py` in m02's ticket `GET-PROCEDURAL-3D-WORKING-END-TO-END` (live tree, read-only).
  - Every 120 s it restored bursts of ≥5 same-second files whose content was an older committed blob back to HEAD.
  - All 16 paths are in its log `stale-revert-1149-restored.txt`.
  - The reverts it undid were g1-m16's mass revert of 12-17 18:39 to 18:47.
- **g1-m20, 19 rows (12-20 03:14 to 03:33).** These were written by the WFC agent session (ticket `WFC-END-TO-END`, note `run-r7-plugin-gate.md`).
  - It wrote sources, oracles, features and notes about once per second while it re-applied its own 12-14/12-15 mutation edits (ChangeSolver work).
  - Those edits had been reverted by g1-m07 (12-16 07:46) and g1-server (12-16 04:01, 12-20 01:39).
- **State now:** all 35 live files equal the journal head (33 equal the evidence write; rows 18 and 32 were edited further by g1-m04 at 12:53).
- **Change needed per fixture: none.** No fixture content changes, so `proposed/` holds no fixture files.

The test sources that *can* write these fixture classes are migrated as proposals: the four wfc generators (see §4 B). The per-fixture table, with writing origin and time, author of the content, the stale version it replaced, the journal head and the live sha256 now, is in `item8/evidence-table.md`, made by `item8/evidence-table.py`.

## 2. The switch and helpers (schema-first, EN/DE)

`🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/`:
- **`🔣️.json`** defines the schema.
  - `Switch` const: `SEMIO_FIXTURES_UPDATE`, enabled value `"1"`; any other value or none is a normal run.
  - `Mismatch` and `Finding` shapes, plus the `Guard` scan policy.
- **`📖️texts/🔣️.json`** holds the EN/DE texts; `README.md` gives the EN/DE docs.
- **Helpers.** A normal run compares and throws or panics with a diff (path, missing/changed, both sizes, line counts, sha256/12, first differing line with excerpts) and writes nothing. The update mode writes atomically (temp beside, rename).
  - `🟦️.ts`: `expectFixtureV1`.
  - `🦀️.rs`: `expect_fixture` / `check_fixture`, compiled into the crate `semio-framework-test-fixtures` (`🧲️fixture-reader`), which gets new deps `semio-framework-hash` and `serde_json`.
  - `🐍️.py`: `expect_fixture`, loaded by path.
- **Snapshot bless (`📸️snapshot/🥂️bless`)** now uses the same switch. The eight private names in `📸️snapshot/🔣️.json bless.environment/disabled` are removed, along with their schema entries.

## 3. Guard and oracle

- **`fixtureGuardTreeV1`** scans every test source (`🧪️tests` folders, `*.test.*`) in TS/JS, Rust and Python. It reports:
  - (a) writes whose target is built from the file's own source location (`import.meta.*`, `__dirname`, `env!("CARGO_MANIFEST_DIR")`, `fixture_path!`, `__file__`, and names bound to them) outside the helpers;
  - (b) private update switches (env names matching `UPDATE|REGEN|BLESS|GOLDEN|FIXTURE_WRITE|RECORD_PHASE|FREEZE`, or a `--write`-style flag in a file that has such a write).
- **Policy.** The lexers blank strings and comments. Bindings resolve to the nearest visible declaration (parameters, for/destructuring/closures shadow). Script closures carry only module-level values. Scratch markers (`mkdtemp`, `tmpdir`, `temp_dir`, `tempfile`, `generated`, …) exclude a target.
- **Independent oracle `🧪️tests/🐍️.py`.** Python files are lexed with stdlib `tokenize`; it is a second implementation of the whole scan.
  - It gives the identical result on the corpus.
  - It gave the identical result on the full pre-incident tree (322 = 322 findings).
- **Third-party check:** the script lexer equals the TypeScript compiler's literal and comment spans (typescript 5.9.3).
- **Language-agnostic corpus `🧪️tests/🔣️.json`** (switch values, mismatch summaries, 35 scan cases, test-source rule) is run by TS, Rust and Python. The normative spec is `🧪️tests/🥒️.feature`.

## 4. Changed files

Base sha256 is from the live tree; new sha256 is the clone. The full table (98 rows) is `item8/changed.md`:
- **item8 core (23):** the new module (11 files), fixture-reader `🦀️.rs` and `Cargo.toml`, two `Cargo.lock` (root and `🧰️framework`, each gaining `semio-framework-hash` and `serde_json` lines in the fixture crate's entry; the two dashboard journey locks are untracked by git and were left at base), seven snapshot/bless files, and `🪞️module-copies/🟦️.ts`. That last test no longer writes a twin module beside the source: the twin goes into scratch with absolute imports.
- **Fork 5 (37):** 25 Python oracles, `gen.ts`, metrics, pins, wire-encoder, print, four TS callers, `📋️project.json`, and two refreshed fixtures (JSON-equal, formatting only).
- **Fork 6 (38):** 20 Python oracles, 10 TS callers, the fleet rings test, `precision`, `output-stamps`, `fuzzy-oracle.mjs`, two fleet Rust tests and the fleet `Cargo.toml`, plus the root lock line. One fixture was refreshed: `📐️blob-bound` (stale before; only `hostReserveBytes`).
- **Fork reports:** `item8/fork-5.md` and `item8/fork-6.md` have the one-line change per file.

### Proposals, not applied

These are other agents' areas or outside the clone. They are under `item8/proposed/`, with a table in `item8/fork-7.md` (path, live base sha256, proposed sha256, change, verification):
- **A.** The 11 replica-engine/authority/state/sidecar and cargo-request oracles, plus three TS callers.
  - The Python ones run green in both modes from real copies.
  - With them applied, the tree guard over the clone has 0 findings (checked with `item8/tree-with-proposals.ts`).
- **B.** The four wfc Rust generators (`🖼️bitmap`, `🧊️3d` outcome, `🧊️3d` mutations, `🧱️grid3d`). These are the writers of the evidence fixture classes.
  - Their `#[ignore]` generators become normal tests through `expect_fixture`.
  - They were not compiled. Drifted committed files will fail their first normal run and need review before any update-mode run.
  - Each of the 10 wfc workspace locks needs the two fixture-reader lines (text in `fork-7.md`).
- **Fork 2 proposals (not verified):** migrated copies of the 25 bim/cad/layout files are in `item8/fork-2/edited/` (per-file shas in `item8/fork-2.md`).

## 5. Test results (clone)

- **Fixture-update TS suite** (`🧪️tests/🟦️.ts`), the same in normal mode and with `SEMIO_FIXTURES_UPDATE=1`: 8 pass, 1 fail.
  - Passing: switch, normal run, update mode, summaries, guard corpus, Python oracle, Python helper, and lexer vs TypeScript.
  - The failing test is the tree guard. It fails only on the 11 handoff files of §4 A and is green with the proposals.
- **Rust** `cargo test --locked -p semio-framework-test-fixtures`: all five new tests pass. Three older tests fail only because the clone lacks the root `📋️project.json` (the repo-root lookup); they do not depend on this change.
- **Bless:** 9/9. This needed a verification shim (`item8/pyshim/python3`) because the clone has no provisioned Python and the live `.venv` lacks mpmath.
- **module-copies:** 2/2.
- **Lock checks:** `cargo metadata --locked` passes for the root and `🧰️framework` workspaces.
- **Parse checks:** strict parse (`stripTypeScriptTypes` transform + `vm.SourceTextModule`) is OK for all changed TS in core and snapshot. `py_compile` is OK. Forks 5 and 6 report strict parse OK for their TS.
- **Fork test results:** see `fork-5.md` and `fork-6.md`. They are green in both modes except environment-only failures (no locked Python env).
- **Open decisions:**
  - The `📐️estimates` oracle disagrees with the committed fixture and the TS test (this predates the change).
  - The `managers` fixture is stale.
  - The `precision` test writes partial expectations if its other tests fail.
- **Environment note:** `clone/node_modules/typescript` is a real APFS copy, not a link, needed by the lexer test.

## 6. Incident

Forks 2, 4 and 6 wrote 36 live files through the clone's former symlinks. All were reverted; the coordinator verified them. The list is in `item8/live-writes.tsv`.
