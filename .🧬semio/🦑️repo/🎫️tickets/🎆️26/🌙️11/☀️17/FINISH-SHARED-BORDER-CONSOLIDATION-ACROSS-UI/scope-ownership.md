# Scope ownership in browser editors

## Shared borders

The Chromium test now lives with WindowChrome and reads its own [geometry expectations](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🗂️WindowChrome/🧪️tests/scope.json). It mounts three editors together and moves a live panel to another editor before its original editor repaints. It then resizes the panel and removes the parent editor’s last panel while keeping a nested editor open.

The earlier implementation left the parent renderer active, cleared the moved panel’s anchor and edge attributes, and left a stale attribute on removal. Each frame now transfers its original attributes and SVG together with resize observation. Cleanup checks whether the scope owns any remaining boxes. Chromium verified one overlay after transfer, a 96 × 48 overlay after resizing, independent retirement of the parent and restoration of authored attributes.

## Editing and plugin lifetime

- The held-command tests use the same per-shell input barrier as production. Six cases originally failed. The suite verifies ordering across shell, document, app and window changes.
- The shell now reads the ordered IDs, blocked selections and prerequisite map from a group plan. The previous caller attempted to filter a plan object as an array. A suppressed prerequisite stays unloaded unless explicitly requested. Protected editors keep their prerequisites during reload.
- The group runner waits for required plugins before opening an editor and waits for dependent editors before retiring their plugins. A refusal leaves the affected branch intact. Independent members can proceed. The six [group cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/group-action.json) compare failure propagation with graphlib.
- Opening a file while another request occupies its reader now yields an English or German retry message. The earlier path threw while formatting a missing label. The document save callback uses the contract’s archive limit and advertises its actual save result.
- The row action sweep suite validates fixture types with Ajv before comparing merged values with Lodash.

## Checks

| Selection | Passed |
| --- | ---: |
| [Shared UI](vitest-dialog-geometry.config.ts), including Chromium | 522 |
| [Editor ownership and routing](vitest-editor-targets.config.ts) | 896 |
| [Interpreter and supporting components](vitest-interpreter.config.ts) | 316 |
| [Transfer notices, retries and group steps](vitest-scope.config.ts) | 83 |
| Bun plugin plans and group actions | 28 |
| Bun held commands | 11 |
| Bun row action sweeps | 7 |

The [UI type check](dialog-geometry-types.cjs) found no errors in six selected sources. The test logs include React act and duplicate Three.js warnings and simulated dropped host effects.

The [renderer check](scope-types.cjs) reported two errors across 1,222 selected sources, down from 18 in the earlier selection. The table renderer reads TableProps.rowHeaders and TableRowProps.header. Both fields exist in the Rust UI contract, but the generated TypeScript declarations still omit them. The repository call for `@semio-tech/ui-contract-rs:generate` timed out after 300 seconds. A follow-up check found no matching scheduler job or lease and the declarations remained unchanged. I left generated files untouched.

## Remaining verification

The [native geometry harness](panel-edges.py) waited more than 300 seconds for the scheduler’s 3,584 MB reservation. I cancelled the queued request and removed its empty output directory. No native binary ran. These tests do not establish end-to-end behavior in every plugin, a complete visual review, or cross-platform parity. See [dialog geometry](dialog-geometry.md) and [native editor targets](native-editor-targets.md).
