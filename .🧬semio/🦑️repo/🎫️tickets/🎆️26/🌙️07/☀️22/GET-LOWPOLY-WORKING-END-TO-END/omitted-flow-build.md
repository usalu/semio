# Omitted Flow Build Selection

Lowpoly declares only Surface. The Vite configuration previously resolved Flow delivery regardless of the declaration, while the distribution artifact input contract omits Flow for that selection. Vite now selects Flow delivery only when Flow is not omitted. The generic missing-Wasm plugin remains active with an optional Flow delivery, so it continues to stub unrelated missing packages; selected Flow continues to resolve its declared publication and remains a required distribution artifact.

The neutral JSON corpus covers Surface-only, Flow selected, no declaration and an empty declaration. Before implementation the new regression failed because the selection export did not exist. The final focused command was `SEMIO_HOST_CAPACITY=off SEMIO_LANGUAGE=en repo tools exec --light bun -- test './🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/⚙️engine/🧭️omission/🧪️tests/🟦️.ts'`: 8 passed, 0 failed. It exercises the real delivery selection, distribution input contract, generic stub and selected publication; the existing independent Rollup oracle verifies omitted module loading and refusal. No full Vite build or browser run was started on this track.

Changed: engine omission helper, its neutral fixture and tests, Vite configuration, and the styling playground stub plugin.
