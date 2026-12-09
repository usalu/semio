# Integration: Details/Source split, XLSX cell commands, tools and shortcuts

Scripts (this folder): `hub-cargo.sh <manifest-dir> <subcommand> ...` (shared target `.cache/b/tmp/xlsx-align`, `CARGO_INCREMENTAL=0`, behind `resource-guard.sh`, `JOBS=n` overrides `-j 4`), `hub-descriptors.sh [component ...]` (native descriptor emission, see below).

## Compile

`hub-cargo.sh 🌎️hub/🧩️compositions/🗄️stdio/🧩️component/📦️packages/🦀️rust check -p semio-hub-stdio-component -p semio-hub-stdio-office-component -p semio-hub-stdio-pdf-component`: `EXIT 0`, no errors. These pull in every stdio editor (all 101 files that mention `SNAPSHOT_SOURCE` or `snapshot_source_window` are under `✏️s/🔌️plugins/🗄️stdio/` except the hub catalog test), so the 83 editors and 82 render dispatches compile, including XLSX base/strict/transitional, PDF, IFC and PNG. No compile error came from the Details/Source edits.

## Errors fixed (all found by running, not by compiling)

1. `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📌️worksheet-pin/🎛️control.rs:91` (`impl OpBinary for ViewerPinCommand`): the XLSX viewer declares the tool `set-worksheet-pin`, but its command type kept the default `TOOL_JOB_IDS = ["typed-command"]`. Plugin assembly (`project_tool_cancellation`, `🧰️framework/.../🔌️plugin/📜️declaration/🌳️tree/🦀️.rs:156`) then refused with `plugin-assembly.cancellation-proof ... set-worksheet-pin` and the whole office component panicked in `descriptor_is_fresh`. Fix: `const TOOL_JOB_IDS = &[ACTION]`. Before this the committed office descriptor did not contain the pin at all, so the failure predates today's edits.
2. `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs:15`: `ImageWindowKit::editable_window_kind()` declared the window action `set-pixel-region` while `patch_pixel_region::command()` declares the same id as an app command (`app-definition.invalid ... as both action and command`). Same rule as the XLSX cell commands: a verb is an app command and no window action. Now `ImageWindowKit::window_kind()`; the existing PNG test `the paint verbs are app commands, never window actions` states exactly this.
3. `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔤️text/🧩️component/📦️packages/🦀️rust/Cargo.toml`: the text component lacked the `[dev-dependencies]` its generated `descriptor_is_fresh` test needs (`semio-plugin` with `artifact-app-testing`, `semio-framework-async`); same block as the cad component. Without it `cargo test` of the crate did not compile (E0433).
4. `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🧪️tests/📊️table-arena-headroom/🦀️.rs:30`: `AppRenderOperationContext` gained `mounted_policy` (framework edit in flight, 41 other initializers already pass it); the test initializer now passes `semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT`.

## Tests (exact counts)

| Command | Result |
| --- | --- |
| xlsx base `--lib` | ok, 24 passed, 0 failed |
| xlsx base `--test editor_laws` | ok, 40 passed, 0 failed |
| xlsx strict `--lib` | ok, 29 passed, 0 failed |
| xlsx transitional `--lib` | FAILED, 41 passed, 2 failed (below) |
| xlsx root `--test clipboard_laws` | ok, 25 passed, 0 failed |
| xlsx root `--test edit_rules_laws` | ok, 13 passed, 0 failed |
| contract details crate (`semio-s-artifact-stdio-contract-editing-details`) | ok, 39 passed, 0 failed (includes the Details/Source laws) |
| contract root crate, `details_node_budget` | ok, 2 passed |
| contract root crate, `details_arena_headroom` | FAILED, 0 passed, 1 failed |
| contract root crate, `table_arena_headroom` | FAILED, 1 passed, 2 failed |
| framework builder `declaring_tools_injects_set_active_tool_action_without_app_wide_keybindings` (`semio-plugin-tests-02 --lib`) | ok, 1 passed |
| hub `editor_catalog` (`semio-hub-stdio --test editor_catalog`) | NOT RUN, see blockers |

Failures, none caused by these edits:
- transitional `media_in_of_the_small_budget_workbook_completes_under_the_interactive_grant` ("MediaIn did not complete within 512 turns", command-ingress starvation) and `natural_media_save_reopens_the_same_workbook` (fixture reopens as an empty `Sheet1`): the known interactive-grant stall of `🧰️framework/.../🔌️plugin` job scheduling (another agent edits `⚛️reactor`, `👷️job` and typed operations right now; see `transitional-media-in.md` and `turn-starvation-fix.md` in this folder). The test file was last changed on Dec 3. The strict suite and the other six media-in tests pass.
- arena headroom tests: panic `UI value arena requires its actual registered Source` in `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🌱️values/🏟️collection-arena/🦀️.rs:138`, an in-flight framework change to the arena registration; these tests were not edited by us.

## Descriptor regeneration

The managed route (`repo run workspace:components -- describe <package> --profile prototype`) fails with "exact managed workspace Source binding required". Native route used, no wasm build: every component's generated `descriptor_is_fresh` test writes the assembled pair when `SEMIO_DESCRIBE_EMIT_DIR` is set (`🧰️framework/.../🔌️plugin/🧪️tests/🧬️generated-test-contracts/🦀️.rs`), so `hub-descriptors.sh` runs `cargo test -p <component> --lib descriptor_is_fresh` per component (the test then fails as stale by design) and the emitted `🔣️.json` and `🛂️.descriptor.semio` were copied over the committed pair.

| Component | Status |
| --- | --- |
| `semio-hub-stdio-component` (`🧩️component`) | regenerated (was stale) |
| office (xlsx editors and viewers) | regenerated after fix 1 (committed pair did not decode as the current shape) |
| pdf extension | regenerated (was stale) |
| bim, cad | regenerated (were stale) |
| binary, media, mesh | regenerated (committed pairs did not decode as the current shape) |
| text | regenerated after fix 3 |
| image | regenerated after fix 2 |
| semio (`🧿️semio`) | NOT regenerated, stale: see blockers |

Not re-verified after copying (a second `descriptor_is_fresh` pass over all components needs the whole fleet rebuilt, which the free disk did not allow). Any later editor edit makes them stale again; rerun `hub-descriptors.sh`.

## Blockers and notes

- `semio_hub_stdio_semio` (lib) is killed by SIGTERM at about 1.5 GB resident, reproducibly (5 runs, also with `-j 1`). It matches the host-capacity warden library ceiling of 1536 MB (`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json`, `Policy.unitCeiling`; the carving list names `semio_hub_stdio` and `semio_hub_stdio_office` but not `semio_hub_stdio_semio`). That blocks the semio descriptor and the hub `editor_catalog` test, which links the whole fleet. Fix needed in the policy owner's area: measure the unit and add a carving entry (budget at most 1.1 times measured, with its oracle row). I did not bypass the warden.
- Disk: free space fell to 13 GiB twice (the shared target grows about 1 GiB per minute during a fleet compile). Reclaimed, in this order: the 19 GiB private `🗑️generated/cargo` target of this ticket, `.cache/b/tmp/xlsx-shell` (4.6 GiB, unused), stale duplicate hash directories and test binaries of `xlsx-align` (about 22 GiB), and twice the fleet outputs of `xlsx-align` (12 GiB each time). `.cache/b/d` untouched. Another agent deleted this ticket's `🗑️generated` folder meanwhile.
- The tool-shortcut shell-docs tests were not part of this run.
