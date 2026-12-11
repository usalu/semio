# Tool Effect and Action Routing

React ShellHost handleSetActiveToolAction normalizes through resolveUtilityActivationV1: an empty request or the current tool toggles to null. It checks the optional expected generation while writing the tool register, constructs the selected plugin instance and window view with the already-normalized active tool, and forwards SET_ACTIVE_TOOL_ACTION_ID directly to program.handleAction. Its response is fed to applyHostEffects.

The applyHostEffects SetActiveTool branch instead calls applySetActiveToolEffect, which assigns toolId or null as an absolute value. It checks effectOwner before each effect and retains a base session and view. Feeding that program effect back through the normal shell action would toggle an already-active requested tool off. Moreover the forwarded action's response is normally passed back into applyHostEffects, so a response emitting SetActiveTool can recurse.

A viable seam is a source-paid direct guest notification after the absolute write, with the exact base-session instance and window view and an effect-owner recheck across asynchronous work. It must not re-enter shell toggle or generation normalization. The response needs an explicit nonrecursive contract for another tool effect while preserving any other legitimate effects and failures. No product edits or runtime tests were made in this audit.
