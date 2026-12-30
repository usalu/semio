# Flow keyboard and pointer parity spot-check

This bounded static audit examined the NodeGraph keyboard connection panel, its current cycle/type/duplicate filtering and dispatch, the WASM keyboard delete/select/focus adapter, and the existing keyboard connection tests. The visible captions beside native selects are inside `SharedBorderRowField`, which renders a wrapping `label`; they are not unlabeled merely because the panel uses `span` children. The panel stops event propagation and handles Escape locally. Keyboard delete reads the session's selected node and edge domains and passes them through the same declared edit-row opt-in.

The existing neutral JSON fixture and Vitest test for keyboard connection compare the acyclic target set with the independent graphlib oracle, and exercise an unnamed input connection, disconnection, announcements and focus in English and German. These tests were inspected, not run in this audit. The pointer path's occupied-input policy and the semantics of replacing a preexisting edge were not established; therefore an apparent difference in target filtering is a hypothesis, not a confirmed defect.

No definite user-facing defect was reproduced within this bounded audit. No renderer, Rust, compiler or test source was edited, and no browser or compiler was run.
