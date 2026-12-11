# WGPU Archive Routing Audit

The WGPU palette invokes dispatch_session_command_with_view in the actions command dispatcher. Only natural file save and open are intercepted; archive export and import fall through to program.handle_command. The action dispatcher must also intercept archive verbs before guest action dispatch, with declared-command owner validation for command addresses.

React document-transfer-tabs exports the focused owner recursive archive and imports bounded picked archive bytes into a fresh instance of that same app. It verifies the captured session and handle around async work, publishes with publishOpenedProgram, and destroys any uncommitted instance. The focused document remains untouched. It reports progress and cancellation. The browser accepts the semio-archive extension and its declared media type.

The WGPU restore_document_archive_bytes loads into the current session, so it cannot implement import. finish_browser_open publishes a natural file by replacing and destroying the prior session, also unsuitable for archive import. Browser picked-file range and release doors and present_media_export_bytes_cancellable already exist; native file-open helpers implement bounded reading and cancellation. ProgramBridgeEntry exposes archive read and observed load. Correct transfer needs progress, cancellation and a separate publication path.

Status: investigation only. No shell implementation or regression test was changed or run.
