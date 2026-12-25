# 🔍️ Static review of the 1223 schema code (2026-12-23)

Copy `~/.frz/features1223`. **Nothing was compiled.** A clean result here does not show that the code compiles.

## Fixed
| File (below `✳️any`) | Error |
| --- | --- |
| `🧬️schema/💡️inferences/🧱️core/📦️packages/🦀️rust/Cargo.toml` | `model-graph/compute` (mounted by this crate) uses `material_hatches`, dependency missing |
| `🧬️schema/💡️inferences/🖌️graphics/📦️packages/🦀️rust/🦀️.rs` | `extern crate semio_framework_value_derive as value_derive;` missing |
| `🚪️io/📤️export/🔋️energy/🧱️library/🦀️.rs` | `cut_hatch`, `surface_hatch` set on the energy target `Material`, which has no such fields |
| `🚪️io/🔀️hubs/📤️export/🦀️.rs`, `📥️import/🦀️.rs` | `SpaceBoundary::Bounded { point }`; the field is `seed` (also wrong in the live tree) |

## Open, editor files (not touched)
- `✏️editor/🧩️entities/📦️packages/🦀️rust/Cargo.toml`: the `mut-any-197, 198, 200, 201, 223, 224, 225` paths do not resolve (`../../../../../🧬️schema` is one level too deep).
- `✏️editor/🧵️gestures/🎯️select/🦀️.rs:168`: `SetStair` literal lacks `winders`.
- `✏️editor/🧵️gestures/🖼️viewports/🦀️.rs:60`: `SetViewport` literal lacks `detail_number`.
- `✏️editor/🎮️commands/📤️export-model/📦️packages/🦀️rust` is not a workspace member.
- `📤️export-model/🎯️host` and `🧩️entities/🪄️macros`: the tree-sitter parser rejects them (not in the base); may be a parser limit, check with rustfmt.

## Checked without further findings
Script `review-1223-schema-check.js` (tree-sitter; needs `node_modules` of the repo; `ATTR=1` for the attribute crate check), compared with the same run on `features1223-base`:
- BIM crates: path dependencies and package names, workspace membership, no dependency cycle, testkit features.
- `use` and qualified paths across BIM crates (existence, visibility), struct literal and pattern fields, arity of path calls, enum match arms.
- Trait impls of local traits (missing or extra methods); all 267 leaves implement `label`, `target`, `diff`, `inverse`.
- Derive requirements on local field types; no `Copy`/`Eq`/`Hash` on types that cannot have them.
- Mutation leaves: 267 variants and descriptors, owner, kind and variant agree, binary tags unique, approved verbs, schema properties equal struct fields, `$ref` targets exist.

## Not checked
Expression types, borrows and moves (only spot-read: naming, drawing-rules, pin-guard), method receivers, trait bounds on framework generics and macro expansions, `x-semio-ui` input compilation. Rustfmt has no default toolchain in this shell, so no syntax run with it.

The remaining entries of the script output (`window_config`, `pack::`, `bim_window_config`, `serde_json` in testkit code, four packages outside the workspace) appear identically in the base.
