# FEM Viewer Archive Replay

Both live Editor-to-Viewer replays accepted a node coordinate edit and then failed to publish the Viewer. The 3D shell reported document archive initialization refused because the original native semantic producer was missing. The normal role switch captures the edited archive and replays its operations before publishing the replacement surface.

Both FEM viewers now use the same cold replay and semantic operation wire as their corresponding editors. Viewer commands remain read-only. The changes use viewer crates' existing Store dependencies. Fresh local Wasm and browser verification are pending.

The Viewer rebuild is queued behind the verified WFC controller. The first FEM build was already linking when the Viewer Store change landed, so its History verification does not establish Viewer archive replay.

The staged acceptance reuses the normal browser role controls in both dimensions. It edits a Demo node, waits for analysis, opens Viewer, checks that the editor Results tab is absent, reopens Editor, and compares the node coordinate against the committed edit. The staging owner verifies the newly linked component and served core before dispatching that scenario.

Both fresh local Browser roles passed independently on ports 6284 and 6285. The 2D and 3D editors preserved their edited coordinates through snapshot replacement while Viewer omitted the Editor Results tab. Reopening Editor restored each exact coordinate. The verified fresh preview byte result and role evidence are documented in [fresh component verification](fem-fresh-direct-component.md).
