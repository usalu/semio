# Native Workspace Paste Graph Audit

The normal route captures the app invocation and source window surface, parks it in Shell documents, advances the original input worker through RuntimeApply, and schedules a second async dispatch. Target resumption checks both session instance and surface token. Mailbox presenter restoration calls RuntimeApply while the cursor retains its original source. Cancellation closes the clipboard worker before closing the retained request and receipt.

Findings:

- Resumption calls `dispatch_session_command`, which supplies no retained view to `dispatch_session_command_with_view`; the original view and placement are recomputed after the async read. Preserve the exact submitted view with the held request.
- `advance` collapses worker faults and absent text to `None`, and `into_system_invocation` turns both into empty text. `bind_workspace_paste` also maps empty text to the retained workspace fragment. Thus a failed or empty external clipboard can paste stale local content. Preserve outcome distinctions and refuse faults.
- Both resumption futures remove the request from Shell before the guest dispatch future finishes. Target revalidation failure and future cancellation drop its retained invocation and text outside `WorkspacePasteRequest::close`; an owned cancellation and retirement route must retain them across the async call.
- Request `advance` changes its own token, received/ready flags and payload text after the callee has consumed its grant. Those transitions lack separate quoted copy work and may not fit the remaining turn grant; stage and account the fixed metadata and text transfer before moving it.

This was source inspection only. No build, test, or runtime clipboard access was performed; compile correctness and the complete cancellation graph remain unverified.
