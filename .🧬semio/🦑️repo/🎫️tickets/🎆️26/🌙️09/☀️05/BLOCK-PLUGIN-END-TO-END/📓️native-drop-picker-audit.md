# Native WGPU drop and original-media picker audit

Native winit supplies a path. Shell deferred-menus drains it and file_drop_target resolves the active window for native drops before asking the document session app for file_drop_port. Guarded and unguarded native drops call read_file_open_answer and dispatch PickedImport; browser WGPU similarly reads the token. Picker-only ports require explicit discrimination before these ordinary import branches.

Native original-media transport exists: Shell doc-open original-picker retains a task and uses ProgramBridgeEntry::deliver_original_media; ProgramBridge wgpu original-media streams fixed pages with receipt checks, progress and cancellation. The current task calls a native PNG chooser and supplies image/png. To support dropped sbrep, bind the retained dropped path to the exact issued picker loan and proper media metadata; the sender can consume an opened file without another chooser or whole-file base64. Preserve owner identity and supersession/cancellation checks.

Browser ShellHost is a separate host; changes there do not change WGPU. No native implementation changes or tests were made in this audit.
