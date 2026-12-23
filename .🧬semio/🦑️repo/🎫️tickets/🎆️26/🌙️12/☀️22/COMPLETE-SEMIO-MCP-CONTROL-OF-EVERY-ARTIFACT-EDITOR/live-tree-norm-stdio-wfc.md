# norm, stdio, wfc: build copy against live

No build ran. Path prefix: `✏️s/🔌️plugins/`.

## Judged files

| path | state | decision | reason |
|---|---|---|---|
| `🀄️wfc/🗿️artifacts/🖼️bitmap/🔨️modules/🏠️host/💡️inferences/📥️route/🦀️.rs` | absent | deleted by its owner | g1-m20 delete, 23 07:46; nothing mounts it |
| `🀄️wfc/🗿️artifacts/🖼️bitmap/🔨️modules/🏠️host/💡️inferences/📥️route/🧪️tests/🦀️.rs` | absent | deleted by its owner | g1-m20 delete, 23 07:46; nothing mounts it |
| `🀄️wfc/🧪️tests/🧫️bitmap-fill-publication/🔣️.json` | absent | deleted by its owner | g1-m20 delete, 22 23:57; nothing references it |
| `🀄️wfc/🧪️tests/🧫️bitmap-fill-publication/🧬️schema.json` | absent | deleted by its owner | g1-m20 delete, 22 23:57; nothing references it |
| `🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🦀️.rs` | missing | copy-only by design | live `preview::render` takes the resource requests; the copy dropped them for an older window |
| `🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🚀️editor-assembly/🦀️.rs` | in-live | already covered | judged in-live |
| `🀄️wfc/🗿️artifacts/🧊️3d/🔨️modules/🏠️host/💡️inferences/🏭️factory-and-solve/🦀️.rs` | conflict | already covered | live request has no `document` field; live also has the newer headless budget |
| `🀄️wfc/🗿️artifacts/🧊️3d/🔨️modules/🏠️host/💡️inferences/📜️contract-and-request/🦀️.rs` | missing | copy-only by design | live `🔁️job-lifecycle` and `🧮️job-core` use `closing` |
| `🀄️wfc/🗿️artifacts/🧊️3d/🔨️modules/🏠️host/💡️inferences/🔁️job-lifecycle/🦀️.rs` | in-live | already covered | judged in-live |
| `🀄️wfc/🗿️artifacts/🧊️3d/🔨️modules/🏠️host/💡️inferences/🦀️.rs` | missing | copy-only by design | live unit test uses `WFC_3D_PARTIAL_MAXIMUM_TEXT_BYTES` |
| `🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` | in-live | already covered | judged in-live |
| `🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🔣️.json` | missing | copy-only by design | live partial is capped by `GRID3D_PARTIAL_MAXIMUM_TEXT_BYTES`, so the description is right |
| `🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` | in-live | already covered | judged in-live |
| `🀄️wfc/🗿️artifacts/🖼️bitmap/🔨️modules/🏠️host/💡️inferences/🦀️.rs` | conflict | copy-only by design | live has the newer request schema (`seed`, no `document`) |
| `🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` | in-live | already covered | judged in-live |
| `🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🦀️.rs` | conflict | already covered | live already passes an owned string to `to_json_string` |
| `🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` | conflict | ported | added `every_declared_action_has_a_handler` after the newer live tests (our test, never published) |
| `🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` | missing | ported | added the `change-tile-symmetry` description; replaced the `commit-fill` one with the wording of 2d and grid3d |
| `🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🦀️.rs` | in-live | already covered | judged in-live |
| `🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧭️dispatch-and-artifact-editor/🦀️.rs` | conflict | already covered | live already has `mod declared_action_law` |
| `🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` | conflict | copy-only by design | g1-m20 rewrote the same `commit-fill-solve` line after our base; its version wins (English still lacks "do not call it") |
| `📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️step-output/🦀️.rs` | missing | ported | `original_next_push_demands` does not exist; `take_completion` added, unused `publication` module unmounted |
| `📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️step-work/🦀️.rs` | missing | ported | framework has no `uses_claimed_completion`/`step_with_completion`; completes with `CompleteDownload` |
| `📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-ifc-geometry/🦀️.rs` | missing | ported | same as step-work |
| `🀄️wfc/🗿️artifacts/🖼️bitmap/🔨️modules/🏠️host/💡️inferences/🧪️tests/🔬️unit/🦀️.rs` | conflict | copy-only by design | g1-m20 removed or rewrote these laws; `document` is already gone in live |
| `🀄️wfc/🗿️artifacts/🧊️3d/🔨️modules/🏠️host/💡️inferences/🧪️tests/🔬️unit/🦀️.rs` | in-live | already covered | judged in-live |
| `🀄️wfc/🗿️artifacts/🧱️grid3d/🔨️modules/🏠️host/💡️inferences/🦀️.rs` | conflict | copy-only by design | live has service, partial cap, headless budget and `restrict_domain` in newer form |
| `🀄️wfc/🗿️artifacts/🧱️grid3d/🔨️modules/🏠️host/💡️inferences/🧪️tests/🔬️unit/🦀️.rs` | in-live | already covered | judged in-live |
| `🀄️wfc/🗿️artifacts/◻️2d/🔨️modules/🏠️host/💡️inferences/🧪️tests/🔬️unit/🦀️.rs` | in-live | already covered | judged in-live |
| `🀄️wfc/🗿️artifacts/◻️2d/🔨️modules/🏠️host/💡️inferences/🦀️.rs` | conflict | copy-only by design | live tests use `Wfc2dHeadlessBudget` and `WFC_2D_PARTIAL_MAXIMUM_TEXT_BYTES` |
| `🀄️wfc/🗿️artifacts/🔲️grid2d/🔨️modules/🏠️host/💡️inferences/🦀️.rs` | conflict | copy-only by design | live tests use `headless_budget` and `WFC_GRID2D_PARTIAL_MAXIMUM_TEXT_BYTES`; `closing` is used |
| `🀄️wfc/🗿️artifacts/🔲️grid2d/🔨️modules/🏠️host/💡️inferences/🧪️tests/🔬️unit/🦀️.rs` | in-live | already covered | judged in-live |
| `🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/✏️editor/🦀️.rs` | in-live | already covered | judged in-live |
| `🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔬️unit/🧰️harness/🦀️.rs` | in-live | already covered | judged in-live |
| `🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🧪️tests/🔬️unit/📦️packages/🦀️rust/🦀️.rs` | in-live | already covered | judged in-live |
| `🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️input/🦀️.rs` | in-live | already covered | judged in-live |
| `📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` | missing | copy-only by design | live app-surface declares `build_selected_evaluation_job`, so `evaluation_work` stays; the rest is already live |
| `🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/🧱️base/🚪️io/📐️geometry/🦀️.rs` | in-live | already covered | judged in-live |

Counts: 4 deleted by its owner, 11 copy-only by design, 18 already covered, 5 ported (38 rows).

## Missing targets

No file of these three plugins breaks a non-test build. The `nested` norm rows and the three pdf `\u{…}` rows all resolve. Nothing was restored: the journal, `.cache/f/lost` and the build copy have no file at the referenced paths.

| referenced target | referencing file:line | crate broken (test code only) | where the right content is |
|---|---|---|---|
| `🧪️laws-1/🧪️tests/command-wire.json` | `🏗️ifc/🔎️details/🧪️laws-1/🦀️.rs:123` | `semio-s-artifact-stdio-ifc-details-laws-1` | `🔎️details/🧪️tests/`: path needs `../` |
| `🧪️laws-1/🧪️tests/source-owners.json` | same file :290, :347, :385 | same | same: path needs `../` |
| `🧪️laws-1/type_value_select_input_tests.rs` | same file :534 | same | `🔎️details/`: path needs `../` (`🧪️laws-2` already mounts that file, so dropping the mount in laws-1 is the other choice) |
| `📤️export/🧪️tests/🧫️fixtures/🏷️written-dialect/🔣️.json` | `🖊️dwg/…/🚪️io/📤️export/🧪️tests/🔬️unit/🦀️.rs:96` | the dwg export unit tests | `🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏷️written-dialect/🔣️.json`: path needs `../../../../🧪️tests/🧫️fixtures/…` |

The laws-1 file is byte-identical to commit `f7277870b18d` and to the build copy, so no fix of it exists to bring over. These path fixes were left undone as outside "bring over".

## wfc coherence

1127 `.rs` files, 1426 literal `#[path]`/`include` targets: all exist (one `env!("CARGO_MANIFEST_DIR")` include was not evaluated). Every `…::job::` import name, every `job.<name>` used in the inference and tool files of the five artifacts, and every `crate::…inferences::` import is defined by text search. This is not a type check.

## Left over

- `📕️norm/…/📇️iso16757/…/✏️editor/📤️step-output/📬️publication.rs` is no longer mounted (not deleted). `publish_claimed_completion`, `rollback_claim_demand` and `rollback_claim` in `📤️step-output/🦀️.rs` lost that caller; the latter two may now warn as unused.
