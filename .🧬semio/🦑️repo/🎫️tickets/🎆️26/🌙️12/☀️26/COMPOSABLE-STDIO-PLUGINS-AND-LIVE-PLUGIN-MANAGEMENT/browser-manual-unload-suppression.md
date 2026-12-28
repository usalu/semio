# Browser manual unload suppression

The WGPU frame worker retains manual unload intent for the renderer lifetime. Successful single and group retirement suppresses background activation, including prerequisite activation. Explicit installation prepares an unpublished candidate and clears suppression only when the exact bridge is accepted; failure, cancellation, or a stale settlement retains suppression and disposes the candidate. A successful group replacement clears suppression for each committed owner. The state is ephemeral and resets with the renderer.

The implementation spans the frame worker's manual-suppression helper, lazy installer, boot activation and worker entry, plus the WGPU ProgramBridge install door and shell install/activation dispatch. The operation's bridge identity prevents an old completion from settling a newer candidate. Required owners are checked before staged publication; a failed preparation disposes its target candidate. Existing on-demand prerequisite activation is not rolled back if a later target preparation fails.

Verification on the current shared sources:

- The direct suppression runner exercised five language-neutral cases against SQLite, actual staging and settlement, cancellation, stale settlement after retry, automatic publication gating, prerequisite order and failed-candidate disposal.
- The staged reload runner passed all 11 authored test bodies, including cancellation routing and candidate disposal. Its standalone deferred-remount case exercises the generic activator, not the production suppression gate.
- The direct lazy-install cancellation race passed. TypeScript transpiler syntax checks and parsing of 25 Rust source files passed. Scoped repository limits checks passed for the six principal changed source files.
- Static review verified that Rust retains the same JavaScript bridge identity and rejects a cancelled candidate before synchronous settlement and shell publication.

No complete renderer or WebAssembly build, browser worker integration run, or live UI end-to-end test was performed for this change. Syntax checks and direct helper execution do not establish compilation or actual browser interaction. Existing managed builds were left unduplicated.

