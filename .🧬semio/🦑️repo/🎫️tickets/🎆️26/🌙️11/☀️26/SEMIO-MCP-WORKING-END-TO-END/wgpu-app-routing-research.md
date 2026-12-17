# WGPU App Routing Research

`DocumentState` owns the live `session` and `spawned_session`. `ActiveSession` contains the real plugin ID, numeric instance ID, app definition and view state. `DocumentState::action_session_for_owner` already validates an explicit plugin and instance against these sessions; `command_session` resolves declared owners and window IDs. Dock window IDs alone do not establish app ownership.

The bridge pump currently belongs to `ShellDockState` and receives chrome, directory and window state, but no document or plugin state. Incoming app commands are refused inside `AgentBridgeState::apply_frame` before the shell sees them. Routing therefore needs an inbound request queue at that boundary, dispatch from the shell frame pump with access to document and plugin state, asynchronous completion and generation-aware disconnect handling. `ProgramBridgeEntry` supplies `handle_command` and native kernel client paths, but the bridge's JSON request needs a precise translation to the kernel command and response protocol; blindly forwarding it to `handle_command` would misrepresent success and omit app frame completion. Instance publication must use live sessions and their real window associations, including teardown and reconnect.

No routing change or test was made. This remains incomplete.
