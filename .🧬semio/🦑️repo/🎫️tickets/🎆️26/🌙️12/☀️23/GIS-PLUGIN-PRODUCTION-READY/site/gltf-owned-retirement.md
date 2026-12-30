# glTF owned retirement diagnostic

The held managed release run `20261228T142200684Z-48725-1xuf12` reported three E0277 errors and one E0308 at `attribute-map-and-defaults/🦀️.rs:26` in `semio_s_artifact_stdio_gltf_model_snapshot`. The derived cursor declaration interprets the original `Vec<Self>` as `Vec<__GltfAttributeTreeOwnedRetirementFields>`, while the seed has `Vec<GltfAttributeTree>`. The held capture was not changed.

The derive now resolves nested `Self` in generated cursor field types to the original owner. The glTF recursive tree opts into `#[retire_owned(recursive)]`, whose existing contract makes readiness constant and bounds cold quote recursion at 64. `Vec<T>` uses the cycle-aware support path and the default zero element-copy width. A regression in `cold-owner` exercises the matching enum shape, checks support and copy width, and compares controlled retirement release with the cold quote.

The focused `repo test-file --dry-run` selected native Cargo test `cold_owner_quote` successfully. The test itself has not run: its route allows a long dependency preparation and the active guest release compile must not be duplicated while capacity is constrained. The release outcome remains unverified.

## Focused test admission

Managed `repo test-file` run `20261228T142652808Z-63931-4n8hd0` was launched. Its output reports the 768 MB command waiting for memory and earlier priority reservations; after 251 seconds it was still queued behind a 2,048 MB command, a 2,048 MB MCP catalog receipt, and a 1,536 MB graph service. No test compilation or runtime result was available at that point.

The MCP call timed out after 300 seconds and the managed run was cancelled (exit 130, signal 2). At 292 seconds the request remained 839 MB short, with 4 requests ahead; compilation never started.

A persistent PTY retry, run `20261228T143226218Z-80076-tkdphb` (session 21810), was admitted after 365 seconds and captured source snapshot `sha256:1f904f4ea7b2`. It entered the managed Rust readiness check; no compilation or test result was available at the last observation.

The managed Rust readiness implementation invokes `repo tools verify rust` with ignored stdio. Read-only Darwin libproc ancestry established that memory-admission waiter PID 99318 descends from the persistent test PID 80076. The repo lease report identifies PID 99318 as a 512 MB `tool-query` waiting for memory; the test remains live.

Current snapshot preparation code describes the initial reservation as preparation-only, removes its preparation capability before the execution child, and runs the prepared result only after the `admit(prepare)` call returns. Separate subsequent admission is therefore consistent with that policy; this observation does not establish whether another execution grant should exist.

## Managed integration evidence

GIS managed guest run `20261228T174531583Z-88468-q39epi` emitted Wasip2 target artifacts for `semio_s_artifact_stdio_gltf_model_snapshot` and `semio_s_artifact_stdio_gltf_mutations_mut_any_11`, with no compiler errors among the first 1,169 records. The linked product and focused behavioral regression remain pending.

The persistent focused run was gracefully cancelled on coordinator instruction to give the production release priority. Immediately before cancellation, `repo leases status` showed readiness PID 99318 still queued for its 512 MB `tool-query`, with no grant, after 18,825 seconds. The PTY reported cancellation bound to snapshot `sha256:1f904f4ea7b2` and exited 130; compilation and the behavioral test did not begin. The fixture remains in place for a later requeue. The Wasip2 compiler artifacts above remain integration evidence only.

## Fleet-only regression attempt

Run `20261228T195405564Z-38696-uctjfs` used `repo fleet run --on any test-file` for the focused cold-owner regression. After the local replica cut became available, g1-m22 declined because its tool implementation was behind; g1-m11 declined because its replica lacked the requester cut; g1-m17 declined for insufficient memory headroom; and g1-m14 was drained. The scheduler reported no worker had room and began retrying. The attempt was cancelled as instructed while waiting, exit 130. No worker executed the test and no local fallback was used.
