# Window utilities and editor feedback

## Program ownership

The primary and spawned refresh paths now use the same utility request handler. A program's refresh cache owns its revision history. The first sight of a window establishes its baseline. Later revisions can select a declared utility or clear the window's selection. Replacing the program creates a fresh baseline. Unknown window IDs are filtered before the shell publishes the controls.

A two-editor trace reproduced missing utility writes and the loss of a sibling's controls, measurements and activity on refresh. Each program now replaces only its own records. Refresh errors are stored by window, cleared on recovery and removed on retirement. An unavailable plugin shows a localized message in its actual windows. Previously it created a placeholder under the assumed name main.

The same language-neutral trace runs through the primary handler and the spawned React hook. It includes a repeated revision, an undeclared utility, two programs using the same window ID, an instance replacement and a missing plugin with two named windows. A reducer test checks failure, sibling success, retirement and recovery.

## Canvas behavior

Single and multiple component drags now share staged geometry updates. Explicit empty selections remain empty. Three.js checks vertex positions, atomic visibility and restoration of the shared geometry after disposal. The checks exercise the preview code with real mesh buffers. They do not simulate a full pointer drag in a running GPU editor.

The paint renderer had an unresolved second preview import. I kept the shared, cancellable window preview as the only import indicator. No separate image is drawn in canvas coordinates. The paint asset cache keeps parsed descriptions until the last reader closes. A shared-image test uses Sharp and checks duplicate cleanup. The Space gesture test now focuses the actual navigator and verifies that a different canvas retains its own gesture.

Immediate and deferred service refusals share English and German wording for availability and capacity failures. Other errors retain their existing handling.

## Verification

| Run | Result |
| --- | --- |
| Editor suites | 899 tests passed in 43 files |
| Ownership, paint, notices and shell state | 141 tests passed in 10 files |
| Component preview and drag | 18 tests passed in 2 files |
| Selected renderer TypeScript check | 2 errors in 1,238 selected sources |

The runs overlap. Vitest logged duplicate Three.js instances and expected warnings from simulated unavailable plugins. The selected check still reports missing TableProps.rowHeaders and TableRowProps.header on generated declarations. Scheduler headroom was negative after the tests and no UI contract generation job was running. See [the table report](grid-viewport.md) and [the generation attempt](scope-ownership.md).

This pass does not verify every app, native target, device size, operating system or visual surface. The wider goal remains active.
