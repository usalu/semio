# Child input key linkage

Frozen 1ca00 tool-run turns called `ArtifactApp::tool_run_child_input_key`, but the app and editor trait declarations and `EditorApp<E>` forwarding were absent. Both canonical traits now declare the existing `(tool_id, snapshot) -> Option<[u8; 32]>` contract, with `None` for apps without child dependencies. `EditorApp<E>` forwards the unchanged tool ID and snapshot, preserving the existing 3D editor’s actual source-key calculation and the turn owner’s child-content-generation pairing.

An existing surface fixture now includes a regression for forwarding different snapshot values and rejecting a different tool. The Rust regression is authored but has not been compiled or run. A source linkage check passed, and the WASI source reader resolved the app and surface crates at 251,321 and 258,688 bytes respectively. No managed build was started.
