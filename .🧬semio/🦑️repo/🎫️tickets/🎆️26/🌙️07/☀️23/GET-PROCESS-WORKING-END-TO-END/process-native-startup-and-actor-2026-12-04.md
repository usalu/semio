# Process native startup and Actor generation checkpoint

Recorded 2026-12-04 07:31 CET.

The canonical Process3D React development invocation produced a fresh 15,238,792-byte native `semio-plugin-describe` executable. The Cargo artifact names the binary target and marks `fresh:false`. The launcher advanced to component preparation. Cargo then observed a concurrent change to the root lock and began the normal input recapture and lock refresh. The launcher remains active and a direct check of its process tree found no listening TCP socket.

The fresh native Viewer run sealed root `9186bd9aab50`, with 178,257 files in three rounds. The held test file matches the live diagnostic change byte for byte, SHA-256 `195093c528a7be03eb83064ead4b01bfc35f0fcf3ebe5ccf6b2fc2af353836e7`. The named test run and archive preflight still need their own verdicts.

The locked Actor exporter entered its admitted compiler after its earlier scheduler wait. Its log shows real Value test support compilation. The seven current Actor typegen ownership and publication tests passed with 23 assertions, using the ticket-generated directory for test artifacts. The installed 8,875-byte mirror still hashes to `7f23f92d52b6d7409314f8cff5094454b0a9f30262cf2e759520d9a388339592`.

A fresh comparison covered 447 tracked entries in Actor and its workspace manifests and locks. The two differing files are the framework workspace manifest and lock. The manifest changes are workspace membership and exclusion lists. An independent TOML walk from `semio-framework-actor` found 243 reachable lock entries in each input and found no differences among those entries. This checks dependency resolution data and Actor’s scoped source. A source-bound native export and the broader Process TypeScript result are still pending.


## Actor export completed · 07:35 CET

The locked native exporter ran exactly `exports_typescript_bindings` and exited 0 on root `a4c0af7995af`. The output is 8,875 bytes and matches the installed mirror byte for byte, SHA-256 `7f23f92d52b6d7409314f8cff5094454b0a9f30262cf2e759520d9a388339592`. The installed bytes needed no update.

The standard strict local Process typecheck started on the eight original paths and sealed `sha256:d588a761fa68`. It reported all eight paths selected and is waiting for its 4,096 MB admission. The native Viewer job was matched to the exact held-root child by its submission event, then moved to the head of the queue without changing the existing running jobs. This prioritizes the outstanding producer of the 200-step and 660-step archive pair. The browser build and dev launcher continue under their own live owners. Neither publication nor a dev listener has appeared.
