# BIM command view borrows

`create-view`, `set-view`, and `coordinate` now use the view reference supplied by the borrowed dispatch context instead of cloning an owned `ViewModel`. `coordinate::world_window` returns the context view with its source lifetime, including on refusal paths.

Their existing Rust fixtures now exercise a nonempty per-window utility map, keep the original view alive for dispatch, and explicitly retire its map after the context is finished. This covers the ownership condition behind the observed drop in each command. Existing success and refusal assertions remain.

All six edited Rust sources parsed with `repo tools exec --light rustfmt -- --emit stdout --edition 2024`. Compilation and test execution are pending the coordinated dispatch-context change and available capacity; syntax parsing is not a typecheck.

The exact browser failure in `wgfo414` rendered all four Demo editor surfaces first. Two `setCamera` invokes began together and one failed. Later `noteShellCommand` and name-edit failures followed. The served WASM stack identifies destruction of `ViewModel` and its seven-entry `active_utility_by_window_id` map. The calling frame contains the unique `bim.camera.window-required` and `bim.camera.pose-mismatch` literals. Cargo compiler provenance names the exact held set-camera source that cloned the view.

The command context itself now borrows the host `ViewModel` for the dispatch lifetime, eliminating its own full copy in addition to the camera handler's copy. Generated typed dispatch accepts that borrowed context. The new JSON-backed camera regression uses the seven-window roster, checks an accepted pose and a refused pose, and checks that the original ordered root is still present before the fixture explicitly retires it. The owning Rust regression build is running.
