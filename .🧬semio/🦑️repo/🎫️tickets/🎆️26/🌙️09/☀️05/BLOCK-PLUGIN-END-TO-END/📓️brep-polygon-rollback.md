# Polygon ring reuse and rollback boundary

`PolygonFacePublication` in `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧠️native-registry/📐️polygon-face-publication/🦀️.rs` owns an unpublished journal. The native `Use` step inserts a coedge only into that private Body, `Lead` links its predecessor, `CloseLead` connects the last and first, `FinishRing` installs the first coedge into the loop and `FinishFace` installs the loop into the face. Before publication, `close_polygon_face` removes journal entries in reverse order under its retained grant and then closes any private boundary. This is the actual reusable algorithm, but the current owner cannot directly consume the staged Block `RingEdgesOutput`.

The exact obstacles are:

1. `plan_polygon_face` resolves a 64-character canonical handle to a live registry `Entity::Wire`; `Wire` owns separately allocated member and vertex vectors. The staged edge owner holds a private Body and source-bound fixed ring plan, not a live wire. `plan_polygon_face_points` instead constructs a new private wire and new edges, so using it would duplicate the already inserted edges.
2. The publisher requires the same `BrepRegistry` address and shape mutation revision throughout. Moving the Body into a registry is possible through its public Body field, but an enclosing retained cursor must keep that registry address stable and fund its owner/index/wire allocations and cancellation cleanup. A synthetic live wire or moving an active registry is not an existing zero-cost transfer contract.
3. `start_polygon_face` mints a fresh face label using `body.new_label()`. Imported source face IDs must instead follow the already-authored label plan. Publication inserts a live face handle and updates revisions; a temporary wire/live-index entry would need an exact retained rollback and source-label-preserving transfer. Neither the existing API nor the staged Body owner supplies this contract.

The clean next seam is an extraction of the journaled face topology builder into a neutral Body-level owner that borrows a validated fixed ring of actual edge IDs, accepts the authored face label and immutable source revision, retains every donor/journal allocation and uses the existing paid close sequence. It must keep interim IDs private, expose a completed face only after `FinishFace`, and return ownership of the same Body. This extraction is not staged as a product change because the current ownership and label APIs do not yet support it safely.

The test-only generator `🧪️stage-polygon-rollback.mjs` produces unapplied `🗑️generated/polygon-rollback-test.patch`. Its native test constructs three preexisting real vertices, curves and edges, then starts the existing point-based polygon publisher, advances with finite grants until it has journaled a coedge, cancels and drains its owner, verifies that the preexisting actual edge values remain and all newly constructed ring records are gone, and retires the registry under finite grants. The point-based publisher creates a separate boundary; this test exercises actual journal rollback and preservation of preexisting edges, **not adoption of those edges as the published ring**. It intentionally does not require the consumed label counter to rewind. The test has not been typechecked or executed. Applicability and Rust syntax alone passed `20261227T114459060Z-99919-epkiyo` and `20261227T114459073Z-99918-q7g48k`.

After the proof, and after reviewing and integrating this test-only patch, its first focused native check is:

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --manifest-path '🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧠️native-registry/🧿️face-publication/📦️packages/🦀️rust/Cargo.toml' --lib retained_polygon_face_rollback_keeps_existing_topology
```

The language-neutral `🧫️brep-edge-reservations.json` records the first journal's reverse closure order; the independent Ajv model verifies denied funding, reverse journal release and preservation of the numeric original edge IDs (`20261227T114408605Z-97438-4pp9ta`). That model is not a native test, cannot establish allocator correctness, and does not prove reuse of the private staged Body.
