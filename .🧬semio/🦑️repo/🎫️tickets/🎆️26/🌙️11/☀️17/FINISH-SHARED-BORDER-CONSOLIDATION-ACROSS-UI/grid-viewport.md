# Grid layout and editor ownership

## Layout

The grid now uses the same column widths for header, body, scroll extent and keyboard navigation. It keeps pinned bands only where a full data cell still fits alongside them. The range footer has a shared top border and stays available to assistive technology when the visible footer would crowd out the grid. A resize brings keyboard focus back into view. Editable cells respect the same row height as plain cells. Colour utilities have one package export each.

The browser test mounts the real interpreter and theme. It exercises ordinary and virtual tables, with plain and editable cells at 720 × 220, 448 × 220, 440 × 220, 218 × 56 and 1440 × 240. Before the changes, narrow views could lose the pinned heading or overlap a cell, wide views left a 224 px gap, and editable rows exceeded the 24 px track. The fixture checks scroll extent, visible edges, keyboard movement, logical positions and focus across resize.

## Ownership and feedback

Window identity and file import now resolve exactly one plugin, app and instance. Ambiguous owners cannot receive the source file. The initiating window travels through file selection and retries. Browser reopen state, held documents and folder follow requests are tracked by program. Late replies cannot replace newer requests or leak across programs.

Pending image feedback is scoped to the shell, program and window. It uses the selected preview, shows progress and clears on completion, cancellation or failure. A delayed notice lets the user cancel an admitted import. English and German notices cover capacity and unavailable services. Unknown errors propagate.

## Verification

These runs overlap and should be read separately.

| Check | Result |
| --- | --- |
| Editor suites | 896 passed across 43 files |
| Interpreter and related suites | 316 passed across 5 files |
| Browser document, folder, feedback and import suites | 64 passed across 5 files |
| Chromium through Playwright | 1 test passed across 20 grid cases |
| Bun document and reconnect suites | 66 passed across 5 files |
| Node window identity with Ajv | 2 passed |
| Selected renderer TypeScript check | 2 errors in 1,231 selected sources |

Neutral JSON cases drive the browser tests and the owner and reconnect checks. SQLite independently replays the reopen sequence. The editor runs also emit warnings including duplicate Three.js imports and deliberately dropped host effects.

## Remaining work

The generated TypeScript contract lacks TableProps.rowHeaders and TableRowProps.header. Both are present in Rust. The prior generation job timed out and no active job remained. The scheduler still reported negative memory headroom after the test runs. Generated declarations were left untouched. See [scope ownership](scope-ownership.md) for generation details.

Chromium coverage does not establish parity across browsers, devices, native shells, devcontainers or all plugin sessions. Native builds and the full visual review remain outstanding. See [native editor targets](native-editor-targets.md) and [panel edges](panel-edges.md). The repository-wide goal remains open.
