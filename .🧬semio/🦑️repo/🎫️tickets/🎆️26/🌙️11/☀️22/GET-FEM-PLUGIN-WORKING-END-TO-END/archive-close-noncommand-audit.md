# Archive Close Non-Command Frontier Audit

The rebuilt archive replay reports the Uncovered demand branch. Three non-command terminal/routing gaps are identifiable from source, but the live blocker has not yet been observed:

- The terminal witness requires `media.original_picker` absent. `picker_close_demands` and `close_picker` provide its exact close implementation but have no callers; no close rung selects it after tool operations drain.
- The terminal witness requires the original reserved mount, receipt and mount-construction owner empty. Natural-file close waits on these fields; the regular close ladder selects tool lease admission only for a pending lease or producer permit. Their existing retirement runs through maintenance-source close with the original caller identity. A replacement caller cannot safely stand in for that source.
- The terminal witness requires the mounted member read slot empty; lifecycle bundles carry only a boolean snapshot, explicitly documenting that no close step mutates it. If this slot survives archive work, the close ladder cannot select its owner.

These are source-level gaps rather than proof of the particular live predicate. The command-source audit is separate. No code was changed in this audit.

The composer now routes picker demand and close after controller, constructor, and eligible natural-file source and before the regular ladder. Both routes use the existing tool-operation-empty gate; `PickerPublication::close_mounted` refuses to borrow a foreign source by returning `AwaitingInput` and uses the exact quoted original lifecycle retirement. No native test was run; a focused live-picker close law requires constructing an issued RawMediaPicker and retaining its original receiving scope, and browser replay will supply the immediate integration check.

Shell import path follow-up: the predecessor archive read dispatches `ReadDocumentArchive` to the immutable `PluginApp::document_archive` generation-fenced envelope/child serialization and returns a frame. It does not create a guest picker, natural-file source or mounted member-read slot. `MountedMemberReadSlot` owns a private optional field with only `empty()` construction and no assignment in the repository; the public member read controls are caller-resident. Thus neither the picker route nor member slot is established as the cause of the browser archive close refusal. The terminal-predicate diagnostic build is needed for evidence.
