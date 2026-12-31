# Member render generation

The member render surface now passes child_composition.child_content_generation to both time_travel.render_snapshot_or and tool_runs.original_view_for, matching the sibling render projections and current ledger APIs. These parameters are child content generations, not wall-clock readings. This keeps stale provisional views from being used after child content changes.

The earlier missing capture_for_render and ArtifactApp::render_window_transient_target diagnostics do not match the live tree: the registry method and trait hook exist, along with Editor/Viewer forwarding. Their real addressed-window semantics were left intact. The changed member source and live transient source parse with tree-sitter; scoped repo limits reported nothing near or over. The unchanged trait file triggers the installed parser on its existing associated-type default at line 716, so parser success is not claimed for that file. Native rebuild remains the coordinated owner’s task.
