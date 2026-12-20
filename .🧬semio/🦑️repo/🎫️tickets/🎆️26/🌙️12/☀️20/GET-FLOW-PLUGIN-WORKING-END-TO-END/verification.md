# Flow end-to-end verification

## Changes

- The Flow editor now passes the shell’s graph selection to its inspector. The inspector reads the selected widgets and resolves their display names directly from the live source. Clearing the selection restores the empty state. A mounted Rust regression exercises the selection and clear events.
- The graph status projection reads the session’s live evaluation publication. A neutral JSON fixture covers the error state previously lost on that path.
- Play acceptance opens the published Flow demo in English and German. It checks the graph and its wires, keyboard inspection and clearing, slider commit, undo and redo, and the addition node’s evaluation status.
- Fixed a duplicate repository cache function declaration that stopped Playwright from loading its configuration. The production opener retains its existing charge policy. The report-oriented reconciliation routine now has a distinct name.

## Verification

- The normal Flow launch route is `repo run @semio-tech/framework-os-dev:activate-flow-react-prototype`. The project graph planner requires a 2 GiB grant and has been waiting for memory on this host.
- Fleet dispatch for the hub Rust check returned a readiness-reader timeout. The local Rust path got through source generation with capacity admission disabled, then refused the compile because native Cargo itself requires an exact capacity reservation. The Rust regressions remain unverified.
- Bun with Play’s own Playwright installation discovered both Flow scenarios. The live browser journey still needs a built Flow runtime.
- The demo asset test and the two cache reconciliation tests passed using native Bun. The cache suite compares the charge decision with an independent SQLite query.
- Fleet blocker `g1-m22-11` tracks the capacity and readiness failure.

## Scope decisions

The Play Flow demo is the browser acceptance entry point. The inspector displays selected node names and IDs. Editing uses the existing graph controls. The acceptance scenarios exercise retained history in the open document. A persisted save-and-reopen journey remains to be verified.
