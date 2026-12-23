# Compile-time rules of the XLSX artifact, stage integration-7 (2026-12-22)

Effective source: `Z/integration-7/tree` over live, minus the stage's one delete. No Cargo was run. Nothing in the stage or live
tree was changed.

## Run

```
.venv/bin/python -I <T>/compile-rules-check.py /private/tmp/claude-501/s/738254330466/scratchpad/integration-7
```

Without a stage it checks live. `--no-limits` skips the source measurement (`compile-rules-limits.ts`, the admission's own
closure counter, run through `repo tools exec --light bun`). Exit 1 on any error. A copy of the stage with three planted faults
(unapproved verb, reused binary tag, reused command opcode) was reported; a clean run of the stage gives 0 errors apart from the
seven limit rows.

## Rules and results

Counts: base 44 mutations, worksheet-pin 1, strict 8, transitional 6; 105 command ids, 122 declared tools.

| Rule (where enforced) | Limit or list | XLSX result |
|---|---|---|
| Approved verb (`#[derive(Mutations)]` const assert, `is_approved_verb`) | 45 verbs, `APPROVED_VERBS` in `📡️spr/🎮️command/🦀️.rs` | all 59 pass |
| Kind equals kebab of the variant | const assert | pass |
| Descriptor variant and semantic kind agree with enum and `SEMANTICS` | const asserts | pass |
| Leaf source: `🦀️.rs` of a direct child of `🧬️mutations`, under this workspace | `validate_leaf` const assert, source authority | pass |
| Descriptor shape (`#[derive(MutationLeaf)]`) | 14 keys plus `editable`, no duplicates; exact owner; kind and opcode kebab with two or more segments; PascalCase variant; non-empty unique outcome classes and surfaces with `rust`; closed enums; payload schema file exists | pass |
| Roster uniqueness (const panic) | kind, owner, textOpcode, binaryTag; table under 1024 slots | pass |
| `x-semio-inverse-rows` | only `fixed`/`perTarget`/`bounded`; `perTarget` names a `.len()` field | pass |
| `retire_cold` required | `Dictionary`, `OrderedMap`, `ColdOwner` in a leaf type | none |
| Grouped or ordered aggregates | `order` permutation asserts | not used |
| Referenced schema `$id`s resolve | schema document index | pass; 10 `$id`s are declared twice (editor and viewer config/presence), the index picks one, so a note |
| Mirrors per declared surface (runtime laws, not compile) | union JSON, proto, GraphQL, TS, text grammar/printer/parser | pass |
| Command wire | opcodes unique, each decoded, bound equals maximum | 2..20 pass |
| Tool roster against factory lists (registration, not compile) | each id in exactly one list; every command id declared | pass |
| `build.rs` of calculation functions | name grammar, three flags, unit and prefix fields | pass |
| Local `compile_error!`, `const _` asserts, `deny`/`forbid` | | none in XLSX; workspace lints are all `warn` |
| Post-monomorphisation assert `retirement::leaf` (`!needs_drop`) | | used only in the unchanged `viewport-index` |
| Paths | 256 characters | pass |
| Source boundary | default 262144 bytes, 32 files, 4000 active lines; XLSX overrides in `⚡️caching/🔣️policy.json` `unitLimits` | **violated, below** |

Records equal the variant name everywhere; only `🔁️calculation-properties` has a folder that differs from its kind (documented
convention, not asserted).

## Violation: source boundary (library units)

| Crate | bytes | files | lines | Live library |
|---|---|---|---|---|
| `xlsx-base` | 1209294 / 262144 | 84 / 32 | 21084 / 4000 | 243089, 23, 3806 (within) |
| `xlsx-base-mutations` | 793877 / 327680 | 71 / 36 | 13662 / 4608 | 290415, 31, 4172 (within) |
| `xlsx-base-vocabulary` | 246610 / 262144 | within | 4843 / 4608 | 4286 lines (within) |

Test-cfg closures are over in live too (base, calculation, mutations, vocabulary, inferences) and in the stage also commands;
they are notes. Bytes within 8 % of the limit: worksheet-edit, worksheet-foundation, retained-inverse, retained-store, inferences.

Effect. The stage's native test logs show `xlsx-base-mutations` being compiled, so `repo cargo test` did not refuse it
(boundary enforcement `report`). `admitCargoSourceBoundariesV1` (`🏗️native-build/📥️source/🎟️admission/🟦️.ts`, called by the
native build driver, component pass and Cargo relay) throws `source.boundary-exceeded` / `source.active-lines-exceeded`; by
reading, the plugin component build for the browser would refuse these three crates. Not run. No limit was raised.

## Proposed split (sizes measured; acyclicity of the moves not verified)

`xlsx-base` (new crates use the default boundary; feature jobs are generic over the editor, so they need not depend on it):

| New crate | Modules of `✏️editor` | ~KB | ~lines |
|---|---|---|---|
| `…-base-print` | `🖨️print` | 122 | 2400 |
| `…-base-data` | `🗃️data`, `🔎️find` | 168 | 3200 |
| `…-base-rules` | `🚦️rules`, `🛡️cell-rules`, `📌️annotate` | 170 | 3000 |
| `…-base-objects` | `🖼️drawings`, `🗂️sheets` | 163 | 2800 |
| `…-base-grid-edit` | `📋️clipboard`, `🖌️fill`, `📑️delimited`, `🧭️edit-rules`, `🔢️typed-entry` | 224 | 3700 |
| `…-base-formatting` | `🎨️cell-format`, `🎨️cell-appearance`, `🔤️formula-entry`, `🗺️sheet-view`, `🗂️table-formulas`, `✍️written`, draft reference | 133 | 2200 |
| remaining `xlsx-base` | editor root, modes, arrays, viewer | ~230 | ~3800 (21 files) |

`xlsx-base-mutations` (as `worksheet-cells` already does: payload and planning move, the `MutationKind` impls stay with the
aggregate): `canonical-edit` (155 KB, 2200 lines, lowest layer); `data-region` with the table, filter and reorder leaves (~112 KB,
1900); `line-edit` with its two leaves (~88 KB, 1700); `cell-formats` with sheet layout (93 KB, 1800); `objects` with drawings,
annotations, sheet rules, document settings, sheet parts (140 KB, 2500). The remainder is about 230 KB, 3300 lines and 34 to 36
files, inside its existing override with no margin on files.

`xlsx-base-vocabulary`: move `🗣️vocabulary/🧮️formula` (5 files, 48 KB, 1155 lines) into its own crate; 3690 lines remain.

## What the script cannot check

- Rust types and trait bounds of derives (`RetireOwned`, `CanonicalJsonTree`, `RetainedClone`, `NativeReceive`, value derive,
  `ArtifactSchema`, DSL records), orphan and visibility rules, exhaustive matches, `app_labels!` locales, const-evaluation step
  budgets, `!needs_drop` asserts.
- The compiled input definitions (errors are emitted as values and fail a law, not the build).
- Field-level equality of proto, GraphQL, TypeScript and JSON schema with the Rust fields: only presence of each mutation is
  checked.
- Generated producers (mutation authority, schema index, TypeScript projections, locks): `repo cargo` reruns them. The changed
  `ArgPresentation` text without a `SchemaMetadata` version bump (integration-7 doubt) has no compile rule I found.
- It parses source by pattern: a new way of writing `SEMANTICS`, action lists or opcode arms shows up as an error to adjust.
