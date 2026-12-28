# glTF attribute tree recursive retirement

The actual `wf0cTt3` WASI compiler output reports E0277 and E0308 in the `RetireOwned` derive for `GltfAttributeTree`: its authored variant was `Array(Vec<Self>)`, and the derive's generated retirement-fields enum resolves that `Self` to the generated enum rather than the original. The actual diagnostics are in `20261228T135742179Z-4925-0xr1ax`.

The glTF owner now explicitly writes `Array(Vec<GltfAttributeTree>)` and declares the existing `#[retire_owned(recursive)]` contract, preserving its actual variant/ownership and avoiding changes to the shared derive. Its other `Self` occurrences are in ordinary trait methods and continue to mean the original type. The existing recursive XML owner and derive's bounded recursive cold-quote implementation establish this pattern.

A new neutral fixture and controlled-retirement regression cover scalar, shallow nested, depth 70 and width 17 values. The test checks cold-quote admission and drives each owner to terminal retirement with funded actions; it has **not yet been compiled or run**. Ticket `gltf-retirement-oracle.ts` independently validates the closed fixture with Ajv and the documented 64-depth/16-element cold boundaries: red on the missing source fix `20261228T140108577Z-12694-pl9n2s`, green `20261228T140128997Z-13390-3cqyvp`. This oracle does not prove Rust retirement behavior. Both new fixture paths are below 256 UTF-16 units.

The recursive flag makes the root readiness answer explicit, but the existing vector implementation does not guarantee constant-time readiness for wide arrays; no such performance claim is made. A normal admitted targeted Rust test and the real WASI compile remain required.
