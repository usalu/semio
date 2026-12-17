# ProgramBridge Coordinator Audit, December 12

The captured coordinator snapshot changed six of 128 scoped paths relative to the December 11 cut: three Cargo locks, surface compositing, plugin-app implementation, and maintenance ladder. The later captured journal contains three successive root Cargo.lock puts and four ProgramBridge puts. The four ProgramBridge event-base hashes match the live files and hashes recorded in the native stage manifest. This is a common textual base for the captured versions, not evidence that the retired replica has applied the journal.

The peer changes form a coupled extraction of wasm program exchange to the semio_renderer_wgpu_program_exchange crate. The peer moves ProgramEphemeralSnapshot from program-bridge-entry into the exchange module, changes the root module to import the external crate and re-export the moved type, and widens visibility for save and archive-drive functions. The staged versions retain the existing module structure and add native media and archive behavior.

| File | Assessment relative to the shared base |
|---|---|
| save module | Peer changes import_media and save_media from pub(crate) to pub; stage adds NativeDownloadSink export. These exact edits can be combined textually. Their need and visibility must be checked with the extracted crate. |
| exchange module | Peer replaces super imports with explicit crate imports, moves the ephemeral type in, exposes modules and functions, and widens drive_observed_archive. Stage changes that function to use a native archive continuation, adds archive-pair reading, and changes error handling. The visibility change overlaps the staged function replacement and requires semantic reconciliation. |
| program-bridge-entry | Peer removes the moved ephemeral type; stage changes distant original-media and archive methods. The edits are textually disjoint but the deletion depends on the type move and new import. |
| ProgramBridge root | Peer replaces the child module with the external crate and re-exports the moved type. Stage adds native exports and changes original-media exports in separate lines. The edits are textually disjoint but the extraction must carry the staged native APIs and dependencies. |

The generated performance-dec10/programbridge-comparison-dec12.zip archive contains the exact event-base, peer, staged and live bytes keyed by SHA-256, peer diffs, and the per-file comparison manifest. Its ZIP CRCs and all content hashes were verified. The manifest stageBase:null records absence of a path-shaped file in the stage base directory; the stage manifest itself names the same four base hashes as the journal. Captured hashes are point-in-time evidence and need refreshing before any use. No stage or live file was edited, and no combined build was run.
