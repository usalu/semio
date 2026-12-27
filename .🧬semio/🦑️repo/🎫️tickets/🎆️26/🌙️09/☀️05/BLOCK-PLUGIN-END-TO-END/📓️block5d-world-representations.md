# Block 5D world representations

The editor and read-only viewer share the 5D model's World3d scene projection. It emits one instance for every nonblank mesh URL, deduplicates exact URLs, and gives each distinct URL a compact full-URL FNV-1a ID with deterministic sorted collision ranks, matching the 3D contract. Grip markers use the part-kind ID as stable owner across representation reorder. Editor markers publish the existing grip interaction target and domain; the viewer omits interaction metadata. The editor surface ID remains block5d-play-world.

A shared JSON fixture covers different URLs with the same basename, duplicate URLs, an empty URL, grip ownership, and expected cross-language mesh IDs. Rust scene tests also check reorder stability, an unrelated large data URL, bounded IDs, and viewer/editor projection agreement. The registered light Bun oracle passed 2 tests and 9 assertions, receipt 20261226T233357660Z-98520-8207ew. Rust compilation and renderer journeys have not run for these changes.

The shared fixture now includes exact FNV mesh-ID vectors, which the TypeScript oracle and Rust scene regression both consume. The updated registered light Bun test passed 2 tests and 9 assertions, receipt 20261226T233357660Z-98520-8207ew. The IDs are compact even for large data URLs and stable under reorder and unrelated non-colliding URL additions.

Every mesh instance now carries part3d's authored quaternion and scale, or identity and unit defaults; its fit revision changes when the pose changes. Grip position and direction remain verbatim: the hub describes coordinates as block-owned and copied verbatim, whereas the 5D import describes a grip's world placement, and neither specifies how part3d's presentation pose relates to those vectors. Applying the same transform to grips would guess at that missing frame contract. The fixture includes a quarter-turn and non-uniform scale. The light Bun oracle passed 3 tests and 13 assertions, receipt 20261226T233617581Z-6354-zachtv.


## Static scene contract review

Reviewed the shared 5D plan and world projection against `Canvas2dScene`, `World3dScene`, the scene JSON helpers, the React world scene record types, marker interaction fields, and the editor/viewer window registrations. Mesh URL and instance pose fields match the renderer records; editor markers provide the grip interaction target while the viewer omits editing metadata. The 5D world surface retains `block5d-play-world`.

The world selection helper takes a marquee method as its first argument and authors the replacement mode separately. The projection had supplied `replace` as the method; changed it to `rectangle` and added assertions for both helper fields to the existing fixture-backed Rust scene test. This is a static contract correction: the updated Rust test has not been compiled or run because native admission remains owned by the parent and no duplicate compiler was started. Previously the fixture oracle passed through the lightweight Bun lane (receipt `20261226T233617581Z-6354-zachtv`, 3 tests and 13 expectations); that result predates this Rust-only correction.


## Viewer interaction and pick routing

Traced the plan host: a primary grip click reaches the shared `interactionSelect` action using the fixture’s `grip` domain and `grip:<id>` target; the part layer is excluded from selection. The editor topology declares the same target and the artifact tree uses the same domain and IDs. The world host likewise resolves each editor marker’s interaction metadata to that grip target. The lightweight plan and world fixture tests passed (receipt `20261227T005815995Z-12696-0pwgtr`, 5 tests and 17 expectations).

Found that the read-only world viewer had no domain but still published an interactive scene: marker pointer handlers then fell back to dispatching `worldVortexSelect`. The viewer projection now sets `interactive: false`, and the shared World3d vortex renderer omits pointer handlers for noninteractive scenes so marker clicks do not consume camera gestures or dispatch actions. Editor marker interaction remains enabled. The fixture records the read-only contract; the Rust projection and React component regression tests cover both sides. A focused independent Bun test invokes the actual React marker component and passed with the existing scene oracle (receipt `20261227T005852067Z-14295-7nwtc1`, 4 tests and 15 expectations). The new Rust and Vitest assertions were not run; no Cargo or graph builds were started.
