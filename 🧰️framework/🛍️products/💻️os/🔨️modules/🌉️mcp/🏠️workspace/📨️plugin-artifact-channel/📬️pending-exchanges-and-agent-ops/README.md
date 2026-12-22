# Design Notes

## Preserved Source Rationale

<a id="source-notes-23"></a>

### 🦀️.rs:23

📬️ One command's answer, as it arrives: the guest's own encoded `AppFrame` bytes off the
`Shell{instance}` message lane.

🧭️ This used to hold a single [`semio_framework::kernel::FixedCommandPage`], because the answer
was read off `Effect::Respond` and a `RequestOutcome`'s bytes are one page. An `AppFrame` is not:
`ReadDocument` answers a whole `Document{pack, spr}`, which for any real artifact is far past
4 KiB, so that ceiling would have refused every genuine answer the moment the lane was read
correctly. The ceiling that does apply is the declared one for a single host↔guest answer,
[`semio_framework::kernel::COMMAND_MAXIMUM_BYTES`] — 8 MiB — and it is still a hard bound, so an
unbounded guest answer is a typed fault rather than an allocation.

<a id="source-notes-37"></a>

### 🦀️.rs:37

🏁️ The command settled and the guest published no frame naming it — the same reading the
React host takes (`🔌️PluginRuntime/🟦️.tsx`'s `commandIngressNeedsReplyStampV1`, which stamps
`AppFrame::Done{in_reply_to}` on exactly this shape so a caller never waits on an answer a
completed command was never going to publish). A caller that needs a real frame reports the
`Done` as the unexpected variant it is; a caller whose verb genuinely answers `Done`
(`LoadDocumentArchive`'s admission and acknowledgement, `TransactionUndo`/`Redo`) reads its own success.

<a id="source-notes-104"></a>

### 🦀️.rs:104

🪟️ A headless agent keeps every lane of a previewed verb. Document operations and owned children go to the guest's
transaction; config and draft operations are held by the channel and applied with `AppCommand::ApplyViewOps` after the
commit (a refused apply undoes the commit). A verb with config or draft operations only runs statefully in the headless
view session. A verb with document operations and a lane no transaction carries (a follow-up, an extension call, window
configuration) stays refused `interactive-job.agent-lane-uncarried`.
