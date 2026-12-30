# Browser owner recovery

On 2026-12-27 the ten paths below were restored from g1-m10. Both g1-m10 and g1-m16 matched the pre-existing importing caller SHA-256; g1-m16 reported each target missing, and g1-m10 bytes matched their advertised digest. Existing differing destinations were refused. See `recover-browser-owners.py` for the scoped verification and restoration. The BIM Vite `📦️release.ts` was missing on g1-m10, g1-m16, g1-m11 and g1-m22. No `3d/model/range` was touched.

All five restored JSON files parsed successfully. Two additional relative imports, `🧰️framework/🔨️modules/🔲️pixels/🖼️image/🧭️orientation/🟦️.ts` and `🧰️framework/🔨️modules/🔲️pixels/🖼️image/🧼️metadata/🟦️.ts`, were subsequently restored from g1-m10: its caller matched the previously verified restored caller, while g1-m16, g1-m11 and g1-m22 lacked both the caller and the targets. Their respective SHA-256 values are `aa77352a9bbb983c68c3290fa25bd3e3db49b26d85d3a5ce0a4408b7f53f27f0` and `a58e2652976bc2689d70dcb906e1984508d484483b7b7cf27e284b7a87d2e1fa`. All recovered source relative imports resolve, and the TypeScript parser accepted all seven restored source files. This is source validation, not a typecheck or runtime test.

The retained UI tree content owner was recovered after the existing nodes Cargo caller matched on g1-m10 and g1-m16, and g1-m16 reported each target missing. The g1-m10 scoped listing contained only source and package metadata, with no content-local tests:

- `036d3698731f7281f89158b9347ecc19ec28f49442ac4d3c20e5e7a10521c4d9` `🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🖼️content/🦀️.rs`
- `f7ab896cea5225314a18de20a5fc7986c7e00d259c176aaf290a8397356ef7d5` `🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🖼️content/📦️packages/🦀️rust/Cargo.toml`
- `f472718bd75f122f2d1efd988acda0912db4733d7394f1bb0708c5aac1fa09ec` `🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🖼️content/📦️packages/🦀️rust/📋️project.json`

TOML and JSON parse, the library and path dependencies exist, and the source and its two referenced sibling modules have no missing explicit path/include references. No native build was run.

- `d197aff61732dea1533e7dc3bcc177cfc0c4337e370872d79959f850b87fb1d1` `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🧵️write/🧪️tests/🧫️fixtures/🔏️digest-cases.json`
- `233291145edb3d8a81d6f5634437fa3122d8173db92e97eab9164000e34f6a17` `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🎨️fill/📐️fit/🔣️.json`
- `8d4d957b007dd3eac326635f7d4c2b4bfa22bb37fe816041c7d7172fa252907d` `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🖼️picture/🟦️.ts`
- `5ffdcf1f76898f392f179b16dbc6aa05b0899cb04c6a57e60cb2bb7845e50a8d` `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖼️picture-pixels/🟦️.ts`
- `31f1c2a90b6660fd6e3b51446a4388ce1f93be8ae3050c74acaab7535c3ee47b` `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖼️picture-pixels/🧫️fixtures/🔣️.json`
- `96999fac0d78f96e9be8bf30bc73cbb6585ce0e9f5f497f39b70d4a4660b357e` `🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/📷️camera-view/📏️clip-planes/🟦️.ts`
- `74874c9e50da6e7144420485cb25ca60ec38acb3acfdd85470f9fbd3446f98bc` `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧹️row-action-sweep/🟦️.ts`
- `148b4c5ad2e5e106be948259999e9acd6c2f3e904f9e21a858cdddea18189bc0` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧹️sweep/🟦️.ts`
- `1aae21e267d3ec05334944b5725422e92c5ada7c6207390cd312471d03a71fb9` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🧭️PanelTabBar/🧫️fixtures/↔️overflow/🔣️.json`
- `8c62b871fe711881f08a35888451ef2b1ffd7b5b5b10549cf9c1d247d17d2fd3` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/🧫️fixtures/⌨️typed-keys/🔣️.json`
