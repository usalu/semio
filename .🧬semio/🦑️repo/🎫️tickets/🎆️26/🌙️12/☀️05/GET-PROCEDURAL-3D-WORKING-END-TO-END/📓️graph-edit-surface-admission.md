# Graph Edit Surface Admission

The React graph dispatcher prepends `surfaceId` to every action. Its existing graph host fixture expects that field on slider gestures. The shared `nodeGraphEdit` schema and Rust decoder previously closed the root to operations and scrub fields, so the actual renderer payload was refused before the 3D slider edit.

The shared schema now allows one optional non-empty string `surfaceId`. The native decoder checks it and still refuses unknown fields, duplicates and invalid values. The surface identity is not used as authority: the 3D action decoder still extracts only operations; existing trusted window context remains responsible for routing.

A neutral corpus covers real offer and commit payloads, a surface-less caller, empty and non-string surface values, and an unknown field. Ajv validated the corpus and existing row laws (3 tests passed). The native shared decoder test additionally covers duplicate surface values, and a 3D admission test consumes the same corpus. The 3D slider transaction fixture now includes the real surface field on all ticks of one press so its existing runtime test checks commit behavior. These Rust tests have not run yet: `repo test-file` could not route the nested test module; focused `repo cargo` is queued for memory capacity. Browser verification awaits a fresh component build.

The active Generation 2D editor initial `nodeGraphEdit` admission calls the same shared decoder, with no separate exact-field fence, and authoring subsequently decodes only operations. A fixture-based 2D admission law now exercises the shared accepted and refused cases. Its neighboring row-law call was updated to the current mutable argument API. The 2D Rust law remains unrun while native capacity is occupied.

The focused `repo cargo` attempt was cancelled after exceeding its 300-second capacity wait; it never ran. Rust decoder, 2D and 3D admission and the full slider transaction tests still need an admitted native run.
