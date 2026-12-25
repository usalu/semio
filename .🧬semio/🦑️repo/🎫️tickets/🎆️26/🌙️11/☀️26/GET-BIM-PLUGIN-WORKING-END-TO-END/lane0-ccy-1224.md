# ✂️ Lane 0 in `~/.frz/ccy`: split before the first-stage features (2026-12-24)

**Not compiled.** No cargo or build was run. Behaviour is meant to be unchanged.

Paths: `A` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`, `M` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model`.

## Why

No crate was over a limit (262,144 B, 32 files, 4000 lines). Five that the features grow had under 400 to about 400 lines free. Which feature grows which crate is a judgement from reading, not measured.

| Crate split | Grown by (rows) | Free lines before | after |
| --- | --- | --- | --- |
| `dispatch-context` | 1, 2, 6, 14, 15 | 140 | 696 |
| `move-storey` | 1, 2, 6 | 222 | 610 |
| `ifc-2` (IFC import) | 2 | 332 | 847 |
| `spaces` | 2 | 342 | 970 |
| `quantities` | 2, 3 | 426 | 1361 |

## Sizes (bytes / lines / files)

| Crate (`semio-s-artifact-bim-model-…`) | Before | After |
| --- | --- | --- |
| `dispatch-context` | 229,512 / 3860 / 19 | 200,631 / 3304 / 18 |
| `move-storey` | 218,653 / 3778 / 15 | 196,328 / 3390 / 14 |
| `ifc-2` | 214,868 / 3668 / 25 | 189,223 / 3153 / 24 |
| `spaces` | 214,307 / 3658 / 13 | 186,229 / 3030 / 11 |
| `quantities` | 210,000 / 3574 / 17 | 156,054 / 2639 / 12 |
| `gestures-snap` (new) | | 29,295 / 572 / 2 |
| `gestures-reshape` (new) | | 22,683 / 403 / 2 |
| `ifc-units` (new) | | 26,917 / 550 / 3 |
| `hidden-lines` (new) | | 28,843 / 655 / 3 |
| `annotation-layout` (new) | | 54,670 / 960 / 6 |

## New crates

Each lives in `<module>/📦️packages/🦀️rust`. The former parent re-exports the module at its old path, so no consumer or test changed its `use` lines.

| Package suffix | Module | Parent |
| --- | --- | --- |
| `gestures-snap` | `A/✏️editor/🧵️gestures/🧲️snap` | `dispatch-context` |
| `gestures-reshape` | `A/✏️editor/🧵️gestures/✂️reshape` | `move-storey` |
| `ifc-units` | `A/🚪️io/📥️import/🏗️ifc/📏️units` | `ifc-2` |
| `hidden-lines` | `A/🧬️schema/💡️inferences/🖼️view-linework/👁️hidden-lines` | `spaces` |
| `annotation-layout` | `A/🧬️schema/💡️inferences/🪧️annotation-layout` | `quantities` |

## Source changes beyond mounts (`ifc-units` only)

- New `A/🚪️io/📥️import/🏗️ifc/🐌️steps/🦀️.rs`: `STRIDE`, `pause`, `pace` (from the IFC import root) and `string_of` (from `🏛️spatial`). Both old places re-export them.
- `📏️units/🦀️.rs`: one `use` line; its `mod tests` mount moved to the IFC import root as `units_tests` (the test drives the whole import); the test's `use super::to_si` is now `use super::units::to_si`.

## Keyboard cursor patch (rebase)

No gesture, manifest or editor source carrying commands or bindings was edited. Editor-side changes are mount lines only:

- `A/✏️editor/📮️dispatch-context/📦️packages/🦀️rust/🪞️mirror/🦀️.rs`: `mod snap` mount → `pub use`.
- `A/✏️editor/🎮️commands/🪜️move-storey/📦️packages/🦀️rust/🪞️mirror/🦀️.rs`: `mod reshape` mount → `pub use`.

`🧲️snap` and `✂️reshape` now compile in their own crates. A patch to either must not use `crate::` paths into the old parent, and a new dependency goes into the new crate's `Cargo.toml`.

## Also changed

- `M/Cargo.toml` (5 members), `M/📦️packages/🦀️rust/{Cargo.toml, 📜️script.ts}`, `📋️build-owners.json` at the root (5 entries).
- Parent `Cargo.toml` of the five: dependency, dev-dependency and `testkit` forward.

## Checked

Closure reader over all 351 BIM entries: every mount resolves, no crate over a limit. 351 manifests: no normal-dependency cycle, BIM path dependencies name the right package. Longest new path 194 UTF-16 units as a live path.

## Open or uncertain

- Compile and tests. `M/Cargo.lock` (and any bridge lock) needs the five packages; not hand-edited.
- New manifests copy the parent's external dependencies, so some may be unused; parents keep dependencies only the moved module used.
- `A/🔮️oracles/🔣️.json` rust subjects were not checked against the new crates.
- `dispatch-context` (696) and `move-storey` (610) have the least room; rows 1 and 2 should put new gesture code into new crates.
