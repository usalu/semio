# Cancellable folder discovery for dropped glTF packages

The browser shell now shows how many files it has found while scanning a dropped folder, with the existing localized Cancel control. Cancellation settles the discovery even if a browser directory page or file callback is still pending. Late callbacks cannot open another entry or submit the cancelled folder. A newer drop for the same mounted program retires its previous folder scan, and unmounting the shell retires its active scans. The normal handoff follows discovery and retains relative sidecar paths.

The mounted progress regression reproduced the old byte-reading label and now verifies the file count, indeterminate progress bar, Cancel signal and retirement. The drop listener tests cover progress, nested sidecar paths, a held directory page and unmount during an active scan. Validation passed 22 drop-listener tests, 16 mounted intake tests and 49 adjacent document-load tests. A Chromium harness ran the actual directory reader with controlled entry callbacks and browser File objects. It returned AbortError before a delayed page completed, then returned three files with the original relative paths and contents on a fresh scan. The affected folder and progress modules passed TypeScript syntax parsing.

The new cancellation covers discovery before files are submitted to the guest. Exact supersession of two already submitted natural-file operations remains open on the React and native paths. The current trace is in [the source review](source-bounded-review.md).

The release descriptor, guarded staging, both local native tests and fleet observer were polled live. Build capacity and the packaged browser check remain pending. No Pages build is staged.
