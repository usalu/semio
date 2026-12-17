# WGPU Instance Census

`FramePumpsCtx` has access to `docs.session` and `docs.spawned_session` and can publish after `ShellDockState::pump_agent_bridge`. `ActiveSession` contains the real plugin, app, numeric instance and `view_state.window_instances`; removing a session from either option naturally removes it from the next census. `AgentBridgeState` needs a last-published census cleared on disconnect and configuration change, an open-state-only publisher, and removal of queued stale `Instances` frames on disconnect. The first census, including an empty one, must be sent after each welcome.

The required wire `artifact_ref` is not present in `ActiveSession`; `SyncState::active_sync_owner` has a `document_key` for the active synchronized document, but it does not establish a corresponding artifact reference for the spawned session or unsynchronized documents. A document key must not be assumed to be an artifact reference. The opening path must retain the authoritative artifact reference alongside each session before a truthful census can be emitted. Publishing sessions also makes the gateway route app commands to the WGPU bridge, which currently rejects every app command, so the census must be coordinated with real dispatch.

No code or tests were changed in this investigation.
