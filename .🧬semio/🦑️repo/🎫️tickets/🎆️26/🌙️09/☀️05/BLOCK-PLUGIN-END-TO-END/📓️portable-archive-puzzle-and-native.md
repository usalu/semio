# Portable archives for Puzzle and the native shell

## Browser regression and release gate

The archive reference guard now uses the same manifest rules as the picker. It recognizes both a size-based file declaration and a portable catalog declaration at application and mode scope. Previously, Puzzle3D and Puzzle5D could import and place a retained mesh, then omit every hash from the exported document.

The two new regression cases failed with no roots under the old guard in `20261229T115754812Z-82103-izj9bc`. The updated archive and picker suites passed all 16 cases and 154 assertions in `20261229T121138135Z-27567-dz9rpr`. Each Puzzle case recovered a 1,440,388-byte mesh through the live AP1 codec against an independent BLAKE3 check. The separate unreadable-history suite passed both cases in `20261229T121106154Z-25929-ukly87`.

The mounted Pages harness now exports the consumer archive, independently verifies the byte tree and mesh, reopens it in a fresh browser context, and checks its placement and durable root. Its fixture-only mode passed in `20261229T115951287Z-88781-4ozgre`. The mounted replay needs the matching Block and Puzzle builds.

## Native import and export

The native shell mounts the portable document commands. Import loads the canonical archive in a disposable guest, validates the byte roster against that owner, and secures all referenced blobs before creating the document archive. Export writes an exclusive staging file and checks the original document identity before publishing. The same staging sink supports the original exact-length saves and a bounded portable stream. A rejected overflow poisons the staging file and cleanup preserves the existing destination.

Rust and TypeScript AP1 writers yielded identical bytes and both restored the other's result in the isolated interop runs `20261229T120347555Z-1382-wsk7ea`, `20261229T120406531Z-2343-admasc`, and `20261229T120415027Z-2778-sf4i1d`. The isolated refusal checks covered corrupt blobs, invalid extent, trailing content and cancellation in `20261229T120812182Z-16688-eajih4`. The native staging sink passed its standalone test and six integration files passed Rust syntax validation in `20261229T121138137Z-27566-hufhs8`. The actual receipt validator compiled against the repository wire types and accepted guest serializer output in the isolated harness `20261229T121256953Z-31879-nuz3rd`. The harness uses a synthetic bridge. A full native compile and mounted dialog round trip remain required.

## Other release gates

The native Block2D and Block5D first drag now has a host-local preview and one committed translation per gesture. The isolated projection proof and limits of the renderer tests are recorded in [Native Block first drag](NATIVE-BLOCK-FIRST-DRAG.md).

The retained BRep picker remains withheld. The unchanged decode gate still stops when the reserved return scope leaves no spendable item budget. [Retained BRep receiver investigation](📝️brep-retained-frontier.md) records the six-turn picker handoff and bounded receiver diagnostics.

The independent Block release had advanced from capacity admission into project graph inventory by the 12:09 UTC check. Block `20261229T113413519Z-97938-rlvs42`, Puzzle `20261229T113528239Z-2596-qpr4bf`, native `20261229T114603854Z-37738-dyw6ml`, and the Puzzle fleet prerequisite `20261229T115400066Z-69447-4ff2qk` were still active. The fleet prerequisite was preparing its pins and the lock. The Pages checkout remains at the previously verified receipt.

## December 29 follow-up

Native archive commands query for byte roots only when the app or one of its modes declares retained byte files. Block2D and other apps without this capability can use canonical AP0 without a guest archive query. The AP0 prefix check accepts valid short archives, including the six-byte protocol fixture. The isolated native save/open harness verified AP1 publication, exact-byte reopen, precommit blob closure and corrupt input refusal as well as opted-out AP0 in `20261229T122033364Z-55809-aa6fsu`. It compiles actual save, open, codec, folder and sink sources with synthetic bridge, manifest and commit services. Native file work runs on the renderer's I/O lane and wakes the host on completion. The native FIFO fixes lost files when an archive is dropped during another transfer and is described in [the native archive integration audit](NATIVE-AP1-INTEGRATION-AUDIT.md).

Promotion now requires both Puzzle consumer candidates and a successful retained mesh round trip. The promotion guard rejects a missing consumer pair in `20261229T121526428Z-39711-loqoi3`. The current receipt-pinned combined watch `20261229T121924430Z-52266-w9ds26` waits for the existing Block and Puzzle jobs and tests the result in scratch. The installed Pages receipt was rehashed in `20261229T121357560Z-34945-euw6qp` as `44f51827c0fa402ede5baa99e4e4b5fbbfe20c8a4ff7be0e6afd4b970f2e3b1d`.

The mounted two-tab script now checks live edits while a viewer is attached, persistence through ownership takeover and the absence of an unnecessary recovered drawing. Its save-state selector follows the current status element. The current source trace for the earlier F8 issues is in [the two-tab reconciliation note](📝️f8-reconciliation-current.md).

The corrected Chrome test reached the real read-only viewer board in F8 and confirmed the editor added and saved a visible handle. The viewer's image stayed unchanged until the timeout in `20261229T122625191Z-74277-b82xvr`. The current viewer source subscribes before reconciling the durable head against the revision it actually opened. All 20 registered component tests passed in the renderer's long-test configuration in `20261229T122306803Z-63453-h46wqs`. A fresh mounted release is still required.

The fleet offload stopped before assignment after 1,980 seconds of pin and lock preparation. Fleet blocker `g1-m16-1203` records the failure. The local Block and Puzzle release requests remain active.

A follow-up BRep diagnostic mirrored the mounted worker's stock relief and cleared the item reservation. The native exact decoder scope then refused a 6,064-byte capacity quote against 4,688 fresh bytes despite held capacity in the same decoder. The original turn assertion and picker exposure remain unchanged. The [BRep frontier note](📝️brep-retained-frontier.md) records the test setup and pending-settlement constraint.

The local Pages checkout passed a fresh Chrome smoke on desktop and phone in `20261229T123014073Z-87280-te54w5`. Block2D, Block3D and Block5D each mounted and reloaded. Measured mounts were 1,779, 1,848 and 1,833 ms on desktop and 1,544, 1,682 and 1,588 ms on phone. The receipt is the same older published candidate named above.

Viewer reconciliation now uses a metadata-only committed revision query. The 19 browser-store tests and 20 viewer component tests passed in scoped verification. The store test asserts that only the head record is read, and a real reopen still validates the stored archive. The new source remains outside the installed Pages build.

The local Block release, Puzzle consumers, native tests and TypeScript check were still active at `20261229T122907511Z-83745-krvoli`. The current release watcher verifies into scratch with both Puzzle consumers after the managed builds finish. The ticket stays open.

## Direct Block candidate after managed admission refusal

The managed Block Pages run `20261229T113413519Z-97938-rlvs42` failed with exit 75 when its observed 1,185-project closure exceeded the default 1,000-project limit. The supported target-specific table now records the refusal and gives only `semio-hub-block-component:build-site` a finite 1,280-project limit. A new managed request is queued. See [the admission audit](📝️block-build-site-admission.md).

The direct release variant build succeeded. It was published into `🗑️generated/s-c1` with the repository's static-site publisher. The compact directory stays under the common 256-character installation limit. Run `20261229T125945889Z-8976-frctsf` produced 306 files, 101,032,314 bytes, site receipt SHA-256 `79c29e7f0925fea0ee30ecdf0262d0ba7d8f2e10969dec9ba58a9c70ff025a80`, Block component SHA-256 `7d487d17c23b30c3c7f06487aae227882119743eb7b6a502e582213313679485` and three verified Wasm cores. Standalone receipt verification passed in `20261229T130102975Z-41695-69st60`. All variants mounted and reloaded on desktop and phone in mounted Chrome run `20261229T130005716Z-17980-wr96kz`; one Block 2D phone startup was 24,112 ms while other runs were 1,377–2,386 ms. English and German inspection names passed on all variants.

The first Puzzle release sequence failed because compiled app channel 25 was stale against host channel 28. Real descriptor regeneration followed by both consumer builds is queued in `20261229T125945584Z-8807-82l0o5`. The receipt-pinned verification against this Block candidate waits in `20261229T130108126Z-43973-n6bifn`. The preceding Pages release remains installed.

The partial mounted suite failed. Both 3D and 5D staged command descriptors omitted `openImportMesh` and `exportPuzzleCatalog` even though live source and the installed site declare them. The 178,062,456-byte linked component was internally consistent with its own receipt. Its source inventory diverged from current Block editor files. This direct distribution command consumes an already published component and can produce an older guest with a newly built shell. A feature-roster check now rejects this combination before the full release gate; it accepts the installed release and rejects the staged candidate in `20261229T130539826Z-63490-28qrt0`.

The corrected 2D journey independently proved IndexedDB head revision advancement, then hit the original replay-producer refusal when reopening in `20261229T130542138Z-64589-fsuojc`. Live Block2D source already installs the explicit cold replay owner and the candidate predates that source. This remains a new-candidate verification step. Pick, undo and redo passed, and the optional Block 3D interaction and 3D/5D layout measurements completed. Further mounted failures are retained in run `20261229T130306482Z-96774-cy9p80`. The current staged candidate is rejected for promotion.

Fresh browser component description followed by direct variant build is active in `20261229T130529556Z-58648-y4vaum`. The target-specific managed Pages request was restarted with the cross-platform staging name `s-m1` in `20261229T130826734Z-37816-mhgsfe`. The Pages checkout receipt was rechecked as `44f51827c0fa402ede5baa99e4e4b5fbbfe20c8a4ff7be0e6afd4b970f2e3b1d` in `20261229T130905906Z-54895-bykk20`.

The scoped admission fixture and independent Python oracle passed with 23 Bun tests and 133 assertions in `20261229T131347410Z-89871-k44l8r`. Only the Block site's named build target gets the measured limit. The current fresh Block release watcher waits in `20261229T131231108Z-47929-xc2iiu` and rejects the stale guest's digest or missing exchange commands before any promotion. See [the release cache audit](📝️release-cache-provenance.md) for the isolated current-checkout model validation path.

The fresh Block component run `20261229T130529556Z-58648-y4vaum` failed in descriptor emission, before compiling a release guest or rebuilding the browser shell. The exact unresolved Store module was `replay_large_source`. The current Store backbone declares sibling paths `replay-large-source.rs`, `replay-source.rs` and `replay-ordinary.rs`; all three are absent on this checkout. This confirmed blocker `g1-m21-718`. The previous Pages build remains installed. The smallest known remediation depends on locating the current matching Store implementations, and the managed site's separate capacity wait continues.

The combined consumer verifier now watches both build receipts together and reports a terminal failure while the other job is still queued. It rejected the failed Block build promptly in `20261229T132440658Z-97866-7582gj`. The current watcher `20261229T132452763Z-1217-ohx7t2` follows the managed `s-m1` Block site and the Puzzle release consumer sequence. It performs the descriptor roster check before cross-plugin browser verification. Neither build had been admitted before this checkpoint. The installed Pages digest was rechecked in `20261229T132410915Z-82309-fy8049`.

## Cohort recovery from the live fleet

The matching g1-m18 replica supplied the 16 absent Store replay and replication files. Their hashes, local owner/test agreement, explicit includes and create-only installation were checked before the fresh build request. This removes the previously observed missing-module condition from the live checkout. Compatibility still needs compilation. The direct descriptor and release shell sequence now runs under `20261229T133607607Z-66119-znbcbf` with its exact browser verifier in `20261229T133618435Z-68275-4vchyg`. The two existing managed Block/Puzzle jobs were live in graph preparation after the stalled 8,448 MiB typecheck was cancelled. The installed Pages release is still the previously verified build. See [the fleet restore evidence](📝️fleet-replay-candidates.md).

Mounted producer checks against the installed Pages release in `20261229T134557231Z-93277-jfsp3c` still failed. Block 3D refused the bad-checksum ZIP and preserved its preview, then failed to open the authored document within that journey. Block 5D opened the signed-zero input and mounted its GLB, but the download was named `Bracket.puzzle-catalog.zip` where the fixture expects `bracket.puzzle-catalog.zip`. These are installed-release observations. A fresh exact candidate and both mounted Puzzle consumers still need acceptance.

## Mounted recheck and current renderer gate

The installed 5D producer passed the corrected casing fixture against the same receipt. The installed 3D producer showed the generic failure within 387 ms of choosing a valid file, then rendered the mesh. Its contradictory feedback remains a failed acceptance assertion. Both observations and the complete receipts are in [the installed Pages acceptance report](📝️pages-d-acceptance.md).

The new direct actor import lane holds a file through exact typed completion and prevents the next dispatch from overtaking it. The focused cases cover synchronous dispatch, specific faults and a retired owner. Vitest reached the correct React config but stopped during module loading on the missing App Channel replay coverage client. The live graph audit found the managed graph worker progressing. It still had the only slice slot, and native compilation and component describe awaited host admission. The candidate verifier remains receipt-pinned and has not promoted a new package.

The Puzzle run 20261229T125945584Z-8807-82l0o5 became abandoned when its owner exited at 1,158 of 1,601 graph entries. The graph host continued with the waiting Block request. The direct registered browser descriptor and Puzzle consumer restart is 20261229T141406245Z-56993-a0cxum, with exact combined verification in 20261229T141413176Z-58621-zkeho6. Neither has a new linked receipt yet.

The staged s-c1 shell enabled the browser document library and passed edit and new-document steps, then the pinned stale guest refused the reopen initializer in 20261229T142901745Z-56658-ykfcdz. The 3D ZIP trace 20261229T143101315Z-86383-0u26f7 confirmed the newer shell reported the CRC refusal once and started opening the valid ZIP. The stale candidate then failed recursive archive ownership closure and kept the previous preview. The current source registers the 2D replay producers and 3D catalog child reconstruction. A fresh linked candidate is required for both mounted paths. See [the initializer audit](📋️initializer-audit.md) and [the closure audit](📋️block3d-closure-audit.md).
