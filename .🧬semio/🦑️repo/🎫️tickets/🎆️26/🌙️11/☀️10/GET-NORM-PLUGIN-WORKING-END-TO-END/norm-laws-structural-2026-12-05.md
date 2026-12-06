# Norm Structural Repository Laws 2026-12-05

Scope: the three compliance cases `path-budget`, `source-budget` and `handle-paths` under `✏️s/🔌️plugins/📕️norm/⚖️compliance/🧪️tests`. Limits are unchanged (240 path bytes; 32 files, 262144 bytes, 4000 lines per crate).

Verdicts (law functions run directly with Python 3.14 from uv, `python -I 🐍️.py`; the system Python 3.9 has no `tomllib`):

| Case | Before | After |
| --- | --- | --- |
| path-budget | 9 paths over 240 bytes (longest 256) | 0 over, longest 240 |
| source-budget | en1990 schema crate OVER 138% | 0 crates over; all en1990 crates below 75% |
| handle-paths | uncovered `curves[].points[].y` | `ok: every handle write path has an edit rule` |

## 1 path-budget

Renamed along the taxonomy; every `#[path]`, `include_str!` and the one JSON reference was updated. The ids and fixtures keep their domain names (`pressure-test` stays a check id).

| Old | New | Reference updated |
| --- | --- | --- |
| din4108 `⚖️checks/💧️part-3-moisture-protection` | `💧️part-3-moisture` | `⚖️checks/🦀️.rs` |
| din4108 `…/📐️construction-cases` | `📐️cases` | `💧️part-3-moisture/🦀️.rs` |
| din4108 `⚖️checks/🌬️part-7-airtightness` | `🌬️part-7` | `⚖️checks/🦀️.rs`, `🧰️framework/…/🗣️dsl/✨️derive/🗂️schema-document-index.json` |
| din4108 `…/📏️pressure-test` | `📏️pressure` | `🌬️part-7/🦀️.rs`, same index entry |
| iso16757 `🧰️check-builders/🧩️part-libraries` | `🧩️parts` | `🧰️check-builders/🦀️.rs` |
| iso16757 `…/🏛️ifc-library` | `🏛️ifc` | `🧩️parts/🦀️.rs` |
| en1993 `📇️catalogue/🧮️evaluators/🔩️plain-and-fastened-fatigue` | `🔩️plain-fastened` | `🧮️evaluators/🦀️.rs` |
| en1991 `🗂️cases/🧪️tests/🔬️unit/annex-bb-probability.tsv` | `bb-probability.tsv` | `🔬️unit/🦀️.rs` (`include_str!`) |

No `Cargo.toml`, `📋️build-owners.json` or `📋️project.json` entry contained any of these directories (they are module directories inside existing crates). Remaining risk: many en1998/en1999/en1992 mutation fixtures sit at 238 to 240 bytes (not over the budget, but with no headroom); they are not part of this fix.

## 2 source-budget

Cause: the EN 1990 schema crate (`semio-s-artifact-norm-en1990-schema`, 251821 B, 5523 lines) embedded all five mutation facet leaves with `include_str!` and, through the law's closure walk, also the `#[path]` mounts of the included mutations Rust file (text and binary io modules).

Fix, following the EN 1993 pattern: the mutation leaves moved behind a `MUTATION_LEAVES` constant of the mutations crate, with one tiny companion crate per twin leaf.

- New crates (registered as members and `workspace.dependencies` in `🗿️artifacts/⚖️en1990/Cargo.toml`, and in `📋️build-owners.json`):
  `semio-s-artifact-norm-en1990-mutations-typescript`, `-graphql`, `-json-schema`, `-proto`, under `🧬️schema/🧬️mutations/{🟦️typescript-twin,🔗️graphql-twin,🔣️json-schema-twin,🛰️proto-twin}/📦️packages/🦀️rust` (each exposes `LEAF`, includes `../<leaf file>`).
- `🧬️schema/🧬️mutations/🦀️.rs` gained `pub const MUTATION_LEAVES` (region `🍃️FacetLeaves`); its `Cargo.toml` depends on `semio-framework-schema-registry` and the four twins.
- `🧬️schema/🦀️.rs` descriptor now uses `semio_s_artifact_norm_en1990_mutations::MUTATION_LEAVES` instead of five `include_str!` of the mutation files.

Result: schema crate and mutations crate both fall below the 75% info band. Cargo.lock files are not hand edited; cargo adds the four packages on first resolve.

## 3 handle-paths

Law intent: every handle write path of a scene must resolve to an editor setter rule of its artifact. VDI 3805 `curves[id=…].points[i].y` was served only by an ad hoc string special case (`map_row`, `curve_points_leaf`) in the edit-rules file; no `SetFieldRule` declared it. The generic engine cannot declare it because `geometry` and `curves` are id-keyed dictionaries (objects, not row lists), so `EDIT_RULES` cannot address them.

Fix at the producer of the vocabulary (`🏭️vdi3805/…/🧬️mutations/🧭️edit-rules/🦀️.rs`): the special cases became a declared table `MAP_SETTERS` of four `SetFieldRule`s (`geometry[].bbox`, `geometry[].parameters`, `curves[].points`, `curves[].points[].y`) with `map_setter` resolving a path to its rule and row id; `resolve_map_edit` dispatches on the rule kind and `can_set_field` consults `EDIT_RULES` then `MAP_SETTERS`. Behaviour kept: a point write replaces the curve's points through `change-curve-points`; `curves[id=…].pointsLegacy` stays unsupported (the template prefix must end at `.` or `[`). One deliberate difference: unsupported `geometry`/`curves` leaves now fall through to the generic engine's error instead of a bespoke message. The scene producer `🎬️scene/📈️diagrams/🦀️.rs` is unchanged: its binding path is now backed by a declared rule.

## Compile check

One job: `repo cargo --store=shared --configuration=prototype --parallelism=2 -- check -p semio-s-artifact-norm-en1990-schema -p semio-s-artifact-norm-vdi3805-mutations -p semio-s-artifact-norm-din4108-checks -p semio-s-artifact-norm-iso16757-checks-common -p semio-s-artifact-norm-en1993-checks --lib` (output in the scratchpad `norm-laws-a/check.{out,err}`). See the result line below.

Result: pending at the time of writing.
