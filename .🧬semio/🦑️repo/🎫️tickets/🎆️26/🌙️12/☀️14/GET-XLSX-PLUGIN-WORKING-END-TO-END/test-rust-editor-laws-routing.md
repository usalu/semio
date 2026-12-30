# XLSX integration test selection

`editor_laws` is registered by the Base package `semio-s-artifact-stdio-xlsx-base` in `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📦️packages/🦀️rust/Cargo.toml`; its root is `✏️editor/🧪️tests/🔬️unit/🦀️.rs`, which declares `mod shell_commands` from `✏️editor/🧪️tests/🔬️shell-commands/🦀️.rs`. The reported selector instead names umbrella package `semio-s-artifact-stdio-xlsx`. In `🏗️build/🦀️test-rust/🟦️.ts::testRustSelectionV1`, the first segment selects exactly one package, and the second selects an integration target only if that package declares it; otherwise it is treated as a library module. Thus the `--lib` report follows current parser behavior and does not indicate the Base integration law was run.

The supported exact address for one existing test is:

```sh
repo test-rust semio_s_artifact_stdio_xlsx_base::editor_laws::shell_commands::worksheet_lifecycle_commands_from_the_palette_settle_through_the_shell_driven_pump
```

The sibling interactive-grant law is `semio_s_artifact_stdio_xlsx_base::editor_laws::shell_commands::worksheet_lifecycle_commands_from_the_palette_settle_under_the_interactive_grant`. Current resolver logic selects Base package, `--test editor_laws`, and the remainder as an exact libtest filter. The printed test count counts requested selectors; it is not proof of actual executed matches. No test job was launched for this read-only investigation.

## Exact test calls at 09:33 UTC

The first grouped request with corrected package names, 20261227T092506709Z-59084-uyuau6, ended with exit 2. Although both second segments resolved to integration targets, one invocation requires the same target name for every test selector. Two supported requests were then submitted for the Base package, one for the two `editor_laws` and one for the six `mutation_laws`. Runs 20261227T093308193Z-90898-dtp972 and 20261227T093308193Z-90899-r6gzt3 are still alive and waited for their 2,048 MB tooling reservation. Neither has executed its requested laws.
