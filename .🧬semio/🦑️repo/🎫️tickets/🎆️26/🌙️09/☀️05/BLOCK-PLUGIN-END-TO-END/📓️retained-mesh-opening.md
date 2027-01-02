# Retained mesh opening before the canvas

The actual World GLB opener now starts verified `semio-blob:` reads before the canvas mounts. Its opening lease keeps the same object URL and verified replicated bytes alive through handover to the mounted consumer. Releasing an opening settles its own waiter promptly. The underlying read continues for other owners and is cancelled after the last owner retires. No decoding is required just to open the bytes.

The opening roster now indexes the next sources once and reconciles against the stable memoized array from World3D. React no longer serializes and parses the roster on each render, which could copy large inline GLB URLs. The change does not eagerly decode inline GLBs.

The retained fixture runs the production World opener and opening registry against the browser blob-store implementation using an IndexedDB double. It asserts pending status before canvas handover and reads the exact resulting bytes. The separate cancellation fixture verifies one underlying read and continued delivery to the second owner after the first retires. Address verification uses the independent Noble fixture oracle. The cases failed on the previous source in 20270101T144825998Z-33306-02s6n2. The reconciliation regression failed in 20270101T144954884Z-39508-wndpuv. The final managed run passed all 22 opening, byte custody, eviction and reconciliation tests in 20270101T145006617Z-40343-jj4o2o.

This verifies source transfer and ownership. It does not show a newly built mounted World drawing the replacement or prove that the provisional model stays visible until then. The canonical Pages producer still waits for memory.

The broader media, draw, and signed handoff suite passed 167 tests across 19 files in 20270101T145107428Z-44717-bqckxi with coherent signed versions before and after the run. The concurrent scene codec check independently passed 19 cases including the actual retained TypeScript cursor. Its Rust codec tests are unrun and the active branch does not yet emit the committed revision into a mounted Block scene.


## Cancel and resume across canvas mounting

The pre-canvas opening now participates in the existing World Cancel and Resume controls. Pausing releases that World’s transfer lease and keeps the decision scoped to the source as long as it still has a World consumer. When the canvas mounts, its source component acquires the same control before the opening hands its lease back. A paused source stays paused until Resume, and Resume acquires a fresh transfer before rendering the mesh. Removing the last consumer retires the pause state, so a later independent opening can start.

The neutral control fixtures exercise a late completion from the cancelled opening, actual handover while paused, explicit resume, and later reacquisition after the last owner retires. Both new control tests were red in 20270101T145249652Z-51892-qqyyex and all 24 focused transfer and opening tests passed in 20270101T145453225Z-60578-i34o23. The mounted React DOM checks also exercise the existing English and German keyboard-focus controls and start the mounted source only after the user resumes. No WebGL or fresh Pages build is claimed.

The standalone registered React suite passed all eight mounted mesh-loading cases in 20270101T145857906Z-77346-gp0lm8, including both localized handovers and keyboard focus. A broader concurrent React run reached the 17 mesh-loading and terminal cases, then the host memory warden terminated the separate document-load worker in 20270101T145612708Z-66071-08h4f2. That run does not qualify as a complete React regression pass.

After restoring the matching WebP EXIF provider from the authenticated peer, the browser media, draw, byte-custody and orientation aggregate passed all 179 cases across 20 files in 20270101T150041836Z-84636-w4wbv5. The signed channel sources were coherent before and after the aggregate.


## Retry before the canvas

An opening that fails before its canvas exists now reports the failed mesh and offers Retry. Retry clears the same World source cache used by the mounted renderer and starts a single new opening. Failure from a retired opening cannot register a retry against its replacement. A failed owner remains alive until retry or handover, preserving the existing failure if the canvas mounts before the user retries.

The neutral pre-canvas retry test failed under the old path in 20270101T150236929Z-92738-f32igd. The updated logic passed the opening and stale-failure cases in 20270101T150302032Z-94438-j55asf, while the combined command could not load a missing PNG row provider. After authenticated recovery, all ten mounted React mesh-loading tests passed in 20270101T150502376Z-3191-yjgcru, including Retry in English and German before the canvas.

The PNG provider was an independent shared replica omission in the browser import graph. The matching local caller and the authenticated g1-m21 caller differed only in an optional progress callback outside the recovered functions. The authenticated 5,178-byte row provider was restored at SHA-256 8606159886f6fe253e4d323ff0fea57f65e8b2610f28c16a3880b20890813cfb after verifying the caller delta and existing ZIP dependency in 20270101T150452776Z-2515-lvwlyu. Sharp independently decoded exact RGBA rows and 144 DPI and the actual encoder preserved the typed cancellation reason in 20270101T150536367Z-5660-gvjzfy.

The shared manifest staging provider and fixture also arrived out of order. Authenticated g1-m18 supplied the exact matching production and test callers, plus both missing siblings. Both files were exclusively restored and digest-checked in 20270101T150704116Z-12596-zvl0bl. A restored legacy draw-hook test now passes the actual Three render material like the renderer does. The resulting browser aggregate passed 205 cases across 22 files in 20270101T150719890Z-13763-1h49vm with coherent protocol sources before and after the test.

## Canvas detachment and implicit mesh identity

The pre-canvas loader now resolves each placed mesh with the same explicit-mesh-or-instance-ID rule as the rendered node. It keeps an owned roster of source controls across canvas attachment, returns the loading leases to the canvas when it mounts, and resumes preloading the current roster after the last canvas detaches. A replaced canvas's late cleanup cannot reopen sources, and a closing World releases controls and transfers without reopening. Paused sources stay paused during detachment until the existing Resume action is used.

The old implementation omitted the implicit mesh and could not return a canvas's handover, reproduced in 20270101T153147850Z-17990-zd32aq. Managed Bun 20270101T153240293Z-21603-hgztgv passed 14 opening tests including the Lodash roster oracle, overlapping canvas ownership and final close. Registered React Vitest 20270101T153247263Z-22178-sxzfak passed 11 mounted mesh-loading cases, including no duplicate transfer while the canvas takes its lease and a paused retained mesh available to resume after canvas detachment. The coherent signed-protocol regression passed 237 tests across 27 files in 20270101T153308871Z-23695-hbhmy2.

These mounted tests drive the production React lease hooks in jsdom. The current-source WebGL, native BRep and mounted Block-to-Puzzle release checks remain pending. The Pages watcher was live and last reported -1,912 MiB against its 1,792 MiB admission threshold.
