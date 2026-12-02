# BIM Browser Control Artifact

The comparison publication uses full-listing snapshot `afa703025d9af1913242b5ef81af039f394f334f95b8642c568167b06205f89e`. It includes the earlier renderer handoff, retirement witness and BIM inference repairs. It predates the Families tracker repair. Native run `wgfo414` staged one component in 11 stages with zero failures and is serving at `http://127.0.0.1:6305`.

The served component receipt identifies raw WASM SHA-256 `29b12a20a2d65a7835355ddabf1917ea40732cbc433dc48c46a8b89085bd9a30` and source tree `41dbf8c263c1d4dd027a5e100898ba692c06111d548795b4b89913f048f76cb2`. The held-source verdict is current. The verifier compared the served receipt with disk, hashed all three served core WASM bodies against the transpile receipt, and checked the selected edits against the source map or the native compiler-input receipt. The window-resource and float-formatter compiler records came from equivalent cached units in the earlier held root and match the comparison snapshot's bytes.

The edited Demo and archive Chromium run is queued on this artifact with 2048 MB of reserved capacity. Runtime acceptance remains pending.
