# Window action routing and control ownership

## Reproduction

The same action name appears in the editor and details pane in [the shared fixture](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🌉️agent-artifact-route/🧪️fixtures/window-actions.json). Only the details action can replace a document. The details instance has a distinct ID. Both panes use the same app command and tool, with different utilities.

The first browser check returned an error for the second declaration. The preview then exposed a shell-prefixed ID and no kind. Further tests showed that the incoming caller could replace the live tool and utility, and that app command previews could miss the addressed pane altogether.

## Decisions and changes

- Browser agent preparation, replacement preview and commit validation resolve the action through the mounted pane. Reversing the declarations or moving focus to another instance cannot redirect it. The replacement guard distinguishes action windows while preserving app command ownership.
- Preview uses the guest window projection. Caller preferences still apply, while the actual window roster, active tool, utility map and per-call utility come from the retained session. Explicit clears stay cleared.
- The Rust headless preview and stateful action paths resolve the explicit window before focus, then allow an unambiguous owner. The stateful view uses the existing per-window projection for utility selection. A separate Rust test consumes the same fixture.
- The linked native navigation run ended with Rust E0061 before the test ran. I corrected the frozen-column call and connected its existing neutral TSV to the retained-tree test. The five-argument helper preserves the child's own inset. A SQLite calculation reproduced all four shifts, including the two right-to-left examples.

## Verification

The Bun artifact suite passed 44 tests and 452 assertions, with SQLite matching the per-kind preview rule. The replacement guard passed 24 tests and 59 assertions. The renderer runs passed 46 tests in four files and 965 tests in 48 files. These counts describe separate runs and may overlap. The [focused type check](action-routing-types.cjs) reported zero diagnostics in four sources. A broader check reported zero diagnostics in 1,262 selected sources from an 8,280-file program. The [Rust parser](parse-action-routing.cjs) accepted five files.

The [isolated utility run](utility-lifetime.md) passed its five-write trace. The isolated mobile tab test passed 1,024 page cycles. The navigation retry and dedicated Rust headless test are still outstanding. I requested the headless test directly from semio-os-mcp-plugin-runtime with the shared Cargo store and a single compilation job. Syntax checks alone do not verify those Rust changes. Native execution and the full cross-platform editor catalogue remain unverified.
