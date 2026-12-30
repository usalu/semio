# Release BRep carriers

No `.sbrep` carriers were present under the ticket generated directory at inspection. The live Block hub tests at `✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/🧪️tests/🦀️.rs:616`, `:713` and `:828` encode the sphere, periodic cylinder and through-hole via the same `encode_source_carrier` contract used by the mounted roundtrip. Cylinder and through-hole writers are explicitly ignored tests; the managed helper selects them explicitly. Browser compatibility still requires running each mounted scenario with the generated file.

Ticket wrapper `🐍️generate-release-brep-carriers.py` is managed run `20261229T150201681Z-33850-jtxh7u`. It waits for successful editor run `20261229T142734375Z-35798-7ln3q2` and Block Pages run `20261229T130826734Z-37816-mhgsfe`, then invokes the existing managed `🐍️verify-native-brep-source.py` modes `browser-fixture`, `periodic-browser-fixture`, and `sphere-browser-fixture` in sequence. The helper prints each generated `🗑️generated/{Window,Cylinder,Sphere}-<uuid>.sbrep` path. No source-bound current native executable was established, so no unverified cached binary is reused. The helper also waits on historical prerequisite receipts; those waits do not themselves prove those runs succeeded.


## Pinned actual-source fallback

`🐍️generate-pinned-brep-carriers.py` compiles the live Block Hub BRep module against the coherent pinned debug graph `semio-s-plugin-block-hubs/d5c0b2820036dea4` and its fingerprint-selected dependencies, with the actual current fixture authoring functions extracted verbatim into a temporary test module. The generator validates the real Window through-hole volume against its fixture, the periodic Cylinder indexed-shell counts and seam, and Sphere tessellation counts, closed-edge incidence and analytic-volume tolerance. Every complete shape passes live Hub `admit`, native Pack encode/decode equality, canonical SBRP encoding and the inline extent bound before any carrier is written. It does not use a substitute shape.

Run `20261229T180016372Z-62087-efdrsc` produced:

- `🗑️generated/pinned-Window.sbrep`: 2,446 bytes, SHA-256 `2c7519b2976d0cb13fe180b9baaaaf2cb8fe5d211d2b78cb1f17c80ea129bd95`.
- `🗑️generated/pinned-Cylinder.sbrep`: 803 bytes, SHA-256 `12d60c3984b49242709d15a861c93a1e1172f939557f32775ba96efd2805ef1c`.
- `🗑️generated/pinned-Sphere.sbrep`: 708 bytes, SHA-256 `e91c2adf02c28039e4c88d96dd023e0c9eb48f285db45db7fd85d4bbc745579a`.

This validates live cold admission and geometry against existing fixture laws. It does not run paid Original-media preview, prove current managed release binaries or establish a browser roundtrip. The pinned dependencies predate current source, so this is not a coherent current Cargo build; the live Hub was recompiled against those explicit pinned dependencies. The separate managed native fixture build remains pending.


## Paid shared preview with exact pinned carriers

The optional `BREP_PREVIEW_CARRIER` mode in `🐍️verify-brep-read-frontier.py` drove each exact pinned Window, Cylinder and Sphere SBRP through the live shared `BrepPickerPreview` page/prepare path, then seeded its decoded snapshot with the cold native decode of that exact carrier's Pack. It completed the live paid `InlineBrepPreview`, checked the complete GLB attachment against the raw input, and retired the preview/picker under the existing paid close. The original source ID, metre unit and Z-up frame were preserved. All three passed in `20261229T180343050Z-17142-watqke`; the generated preview files are `🗑️generated/pinned-{Window,Cylinder,Sphere}-preview.glb`. The SDK helper was extracted verbatim to bridge the pinned old SDK; the live Hub was recompiled against its explicit pinned graph. Paid native decode was deliberately bypassed by the seed, so this is not its proof and is not a mounted browser run.

Independent glTF Validator and Three.js checks in `🧪️pinned-brep-preview-oracle.mjs` passed `20261229T180501154Z-73075-y6o9qm`: Window 48 vertices / 32 triangles with through-hole ray and volume; Cylinder 96 / 92 with seam and volume; Sphere 42 / 80 with radial normals, closed edge incidence, Euler characteristic and volume. The GLB SHA-256 values are Window `14e985d0baf1ff506a437588355cc32a36246d8b13a5023b61ca9a056b06fd25`, Cylinder `44ed635bc79e30aeda12490eb8250aee6f87fa4ec056c181f4e3952fc2073b19`, Sphere `d6ac0e586a83d57d5bbd05928df093a1a06ce3a8820b8cd9c073cfb0a8a9af70`. No inline-profile refusal was observed for these fixture-seeded paths.
