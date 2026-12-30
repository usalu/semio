# Sheet viewport preview boundary

The ordinary interactive viewport ghost is produced by the retained `BimCommandWork` through `gestures::settle` and `canvasPointerMove`. The staged paid reference belongs to that pending-command route and supplies the same `ToolContext.on_view` for hover and placement.

The agent pure-command path is separate: `PureCommandRequest` dispatches `PureInvocation::Action` to `preview_addressed_action` and `PureInvocation::Command` to `preview_addressed_command`; both converge on `begin_agent_lane_preview`. It owns `OriginalTypedCommandSource`, not `PendingLatestWinsCommand`. The staged patch explicitly refuses that dry-run when a sheet viewport command requests a reference, rather than reporting a preview from a different plan. The BIM hook is limited to the viewport utility, so unrelated sheet commands do not acquire a reference or incur this refusal.

The same object-safe funded capture adapter can be reused for full parity, but the preview source needs its own capture and authority slots, original-bound acquisition, snapshot transfer into its preview context, and cancellation/refusal retirement. There is no existing shared pending owner to which the adapter can safely be attached. Neither the staged pure-preview refusal nor the interactive ghost has been exercised in a native build. No claim is made that the agent preview is complete.
