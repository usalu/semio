# glTF projection test dependency repair

Removed the ordinary dependency from glTF inferences to the projection test wrapper. Live production code uses the decoded-accessor owner directly; the repository scan found no source use of the wrapper library. The test wrapper remains a named explicit glTF workspace member and its manifest and source remain unchanged.

All ten affected locks dropped the inference-to-wrapper edge. The glTF workspace retains the wrapper package because it is a member; the other nine dropped its now-unreachable package entry. Before writing each lock, an in-memory TOML comparison asserted that the only package graph differences were exactly those two edits, preserving every unrelated package record, source and version. No other dependency of the wrapper was exclusively referenced by it in these lock graphs.

Changed production paths:

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🧑‍💻dev/🧩️composition/Cargo.lock`
- `✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock`
- `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/Cargo.lock`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.lock`
- `✏️s/🔌️plugins/🌀️procedural/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.lock`
- `✏️s/🔌️plugins/🌍️gis/🏭️bridge/Cargo.lock`
- `🌎️hub/Cargo.lock`

Language-neutral fixture `gltf-lock-contract.json` and independent Python TOML verifier `gltf-lock-contract.py` passed manifest, explicit workspace membership and ten lock contracts (run `20261220T090143106Z-45465-ie3w7w`). Offline locked no-deps Cargo metadata succeeded for glTF and Process3D (runs `20261220T090102614Z-44431-60iuod`, `20261220T090102611Z-44432-yfugk7`), which verifies workspace discovery but does not prove complete lock resolution. Full offline metadata through the lightweight direct registry ingress was refused by compiler custody before lock validation; a governed `repo cargo` route is needed for full resolution later. `repo limits` for both scopes independently reported an unrelated pre-existing concurrent stale edge `semio-plugin-composition-publication -> semio-framework-value-native-decoding`, not modified here. No heavy compiler was started.
