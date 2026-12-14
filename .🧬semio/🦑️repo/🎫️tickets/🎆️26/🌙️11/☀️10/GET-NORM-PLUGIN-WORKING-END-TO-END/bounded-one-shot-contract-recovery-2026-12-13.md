# Bounded one-shot contract recovery

DIN managed run `20261213T044655011Z-89597-zuncrh` stopped at `semio-plugin-instance-dispatch`: the admitted bounded command calls `A::bounded_one_shot_reduce`, but its `ArtifactApp` trait lacked that method. Existing `ArtifactBoundedOneShotInputs`, proof and dispatch machinery, and actual FEM 2D and 3D `ArtifactEditor` implementations already use the same named reducer. No retained copy of the exact app trait with the hook was located.

Restored the typed reducer method on `ArtifactApp` and `ArtifactEditor`, with fail-closed unsupported-owner defaults, and forwarded `EditorApp<E>` to the editor implementation. Existing proof, lease, output lane and child-emission checks were left intact. Each file was re-read and matched against its preimage before writing.

A direct tool-wrapper Cargo attempt `20261213T045244035Z-96002-4kvihz` refused before compilation because compiler ingress required the enforcing store. The supported `repo cargo` check for `semio-plugin-instance-dispatch` and `semio-plugin-decl-surface` passed in managed run `20261213T045331071Z-96109-ijdk67`. It ran a cold p9045c lane, and its normal disk controller reported 695.9 MiB reclaimed during admission. This is native type and build verification, not mounted execution of FEM bounded commands; no integration test was run.

Live hashes at completion, not immutable source capture:
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs`: `fb1f0ffdb2a7d8abf1541b79f13700cb64262eb26c5350cc187dca1e4a65ab5d`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs`: `4e27ceac5bd5503130b0c8042990eb110e02ec00d804809208b596d6227ac53f`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs`: `06408e0ab3c7b3ff69992103df3e5ca40b9e955c2720e5e6264ab0a0ad1cb0e6`
