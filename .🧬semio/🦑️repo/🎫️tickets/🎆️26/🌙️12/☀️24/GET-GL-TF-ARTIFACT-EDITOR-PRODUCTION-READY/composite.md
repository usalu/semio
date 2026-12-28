# 🧩️ Composite lane (also owner of the mutations crate, mutation-support and edit rules)

`G/🧬️schema/…` paths are under the glTF `♾️any` subset.

## Changed

- `🧬️schema/🧬️mutations/🧩️composite/` (new) with fixtures, oracle and tests; mounted in the mutations crate root.
- `rewire` remaps indices in `extensions` and animation pointers; delete kinds refuse entries referenced there.
- Change kinds no longer refuse out-of-range values, so every undo of them applies.
- Base colour, metallic-roughness and texture inverses restore a spelled-out default `pbrMetallicRoughness` block.
- Truncate sets the URI it is given; its inverse restores the old one. `x-semio-inverse-rows` 2 on truncate and three material kinds.
- Edit rules: `/transform` gesture removed; refusals are localized notices; typed topology mode and morph weights are checked.
- `🧬️schema/🧬️mutations/🧪️tests/🔁️inverse-property/` (new): every kind applied and inverted.

- `restoring` on 28 payloads (change, bind, create): inverses set it only when a restored reference dangles; it skips that check. Commands and edit rules never read it from a person.
- `scene_assembly` reports out-of-range values (`🧫️fixtures/values.json`).

## Verification

- `repo tools exec --light bun -- composite/expected.ts`: ran; the oracles wrote the fixture expectations.
- `repo test-file …/🧩️composite/🧪️tests/🔬️unit/🟦️.ts`: queued, no result.
- `repo cargo … check -p semio-s-artifact-stdio-gltf-mutations`: queued from 18:34, never got a lane, cancelled on the coordinator's order. **No Rust is compiled or tested.**

## Open

- `repo run @semio-tech/dsl-derive-rs:generate` waits on the coordinator's list.
- Editor commands are now the only range gate for typed material, sampler and camera values.
