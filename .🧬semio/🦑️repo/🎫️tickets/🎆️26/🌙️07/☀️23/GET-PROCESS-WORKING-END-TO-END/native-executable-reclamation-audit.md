# Native Executable Reclamation Audit

Read-only scan of ticket `🗑️generated/native-tests/build`, excluding active WASI `native`. No file was deleted. Six regular executable or temporary/object candidates above 100 MB were found, all link count 1 and with no open handle at inspection. None qualifies for the requested recommendation: no newer matching successful executable/receipt was established, and several are exact targets of the queued native work. Their removal would force an expensive relink and may discard the only quick diagnostic evidence.

| Relative path in `native-tests/build` | Logical bytes | Local mtime Dec 2 |
| --- | ---: | --- |
| `debug/build/semio-s-artifact-process-process3d-editor/5766ef36a5a3fd1a/out/semio_s_artifact_process_process3d_editor-5766ef36a5a3fd1a` | 1,679,229,504 | 05:35:10 |
| `debug/build/semio-hub-process/74cf9fd8cefea8b6/out/semio_hub_process_router-74cf9fd8cefea8b6` | 1,592,753,944 | 07:05:54 |
| `debug/build/semio-s-artifact-process-process3d-editor/f35614396066ff26/out/process3d_history_archive_door-f35614396066ff26` | 825,937,712 | 05:30:40 |
| `debug/build/semio-s-artifact-process-process3d-editor/52f59279ef800519/out/process3d_panels_workshop-52f59279ef800519` | 814,731,104 | 05:27:33 |
| `debug/build/semio-s-artifact-process-process3d-editor/7a0cf1526b54569b/out/process3d_undo_latency-7a0cf1526b54569b` | 812,129,488 | 05:38:53 |
| `debug/build/semio-s-artifact-process-process3d-editor/65356e0386d87cba/out/process3d_example_archive_door-65356e0386d87cba` | 812,055,408 | 05:22:45 |

The archive-door binary has an already documented passing focused predecessor-overlap replay, but that is not newer matching complete-target evidence. The Hub router has a pending corrected registration run. These facts argue for retaining them. No large failed-link temporary output satisfying the requested evidence was found. All observations can change as the shared worktree and build progress.
