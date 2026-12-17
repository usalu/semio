# Plugin Coverage Audit

The headless MCP registry is projected from the configured native publication, not directly from the authored plugin inventory: `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧭️plugin-paths-and-descriptor/🦀️.rs` (`load_plugin_registry`). A plugin absent from that selected publication cannot be discovered by this route even if authored. The precise inventory/publication difference was not established in this audit.

Model readiness is a separate gate. `📡️stdio/📦️component-models/🟦️.ts` iterates the selected catalog and withholds retained models that fail verification until republished; only admitted, mode-bound model locations enter the manifest. Missing models are handled as typed refusals (`🕳️missing/🟦️.ts`) and built in a fresh `repo run <project>:component:<mode>` child (`🚀️child/🟦️.ts`), which can fail or be cancelled. A listed plugin therefore does not establish operational readiness.

Capability execution may also require models for contributors: `📡️stdio/📦️component-models/🧩️closure/🟦️.ts` includes contributors of consumed capabilities extending the requested plugin or its transitive dependencies, but excludes unrelated hosts. Availability of the root model alone is insufficient. A principal without scopes receives permission denials for policy-gated tools (`🌉️mcp/🦀️.rs`). These are distinct from inventory omissions. Counts and live readiness were not measured; no full end-to-end coverage claim follows from the static review.

## Measured inventory, 2026-12-16

Independent scan of repository `🔣️.json` files with `role` plugin/extension and `manifest.pluginId` found 78 descriptor files representing 77 unique IDs: 51 plugin and 27 extension descriptor files. The generated registry `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🔌️plugins.json` has 75 IDs, exactly matching all 75 IDs in its adjacent `🦀️catalog.json`. All 75 catalog IDs occur in the descriptor scan. The two descriptor-only IDs are test fixtures `neutral-host-fixture` (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️testing/🧩️component/🔣️.json`) and `contract-test` (`🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🧫️fixtures/📦️catalog-package/🔣️.json`). `cad-extension-spatial-shape` occurs twice in the broad scan, one occurrence being its authored component; the scan includes testing paths, so the duplicate does not establish a production collision. The generated catalog is a particular publication, not evidence that the current MCP process selected it.

The local products partition mount `.cache/b/p/m` was present and a recursive search found zero `head.json` files. The expected model layout is `browser/{prototype|release}/component-models/<crate-path-hash>/head.json`; therefore no component-model heads were visible in this mounted products partition at inspection time. Storage may be mounted or selected differently during an active lease, so this is not proof of global absence or server runtime readiness. A head alone would not prove verification or contributor closure readiness.

## Native publication stamp failure

`⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts` invokes `declareFormatStampV1("native.publication", nativeStorageSchema)` at module load. The format-stamps schema's `Protocol.const.stamps` has no `native.publication` entry, so the declaration is unknown and raises `SEMIO_STAMP_TABLE_INVALID`. The declared schema comes from `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧬️schema/🔣️.json` through its TypeScript re-export. That schema has no clearly named publication stamp constant; a precise pointer cannot be inferred safely from existing code. The writer resource prefix is `native-fixed-image:` (platform storage writer and shared-read schema), already bound to `cache.graph-image` in the stamp table. A fix needs an explicitly authored publication stamp and its table entry/binding; assuming an unrelated version constant would be speculative. No source was changed in this audit.

## Descriptor UI inventory

The 75 generated catalog rows resolve to 75 existing owner descriptors. Counting `manifest.apps`, each app’s `windowKinds`, and each app’s `actions` gives **308 apps, 792 window-kind declarations, and 6,808 action declarations**. These are authored declaration counts, not unique IDs or proof of MCP publication or executable behavior. All 49 plugin-role owners declare apps and windows; all 308 apps have an ID and at least one window. All owner IDs and roles match their registry rows. These checks are heuristics, not semantic validation.

Of 26 extension-role owners, 25 declare no apps or windows, consistent with their extension role. `playbook-module-procedural` declares one app, six windows and 29 actions. The extension grouping is role-based and does not prove each contribution is operational. The retained `📊️inventory.py` reproduces the inventory.

| Plugin | Role | Apps | Window kinds | Actions |
| --- | --- | ---: | ---: | ---: |
| animate | plugin | 2 | 2 | 60 |
| architect | plugin | 2 | 6 | 53 |
| bim | plugin | 2 | 9 | 141 |
| block | plugin | 6 | 7 | 129 |
| cad | plugin | 2 | 5 | 57 |
| cad-extension-aec-building | extension | 0 | 0 | 0 |
| cad-extension-aec-building-energy | extension | 0 | 0 | 0 |
| cad-extension-aec-building-structure | extension | 0 | 0 | 0 |
| cad-extension-spatial-shape | extension | 0 | 0 | 0 |
| dag | plugin | 2 | 3 | 64 |
| demonstrator | plugin | 6 | 9 | 146 |
| draw | plugin | 2 | 2 | 53 |
| energy | plugin | 2 | 8 | 361 |
| fem | plugin | 4 | 6 | 87 |
| flow | plugin | 2 | 6 | 72 |
| flow-extension-bim | extension | 0 | 0 | 0 |
| flow-extension-brep | extension | 0 | 0 | 0 |
| flow-extension-dictionary | extension | 0 | 0 | 0 |
| flow-extension-draw | extension | 0 | 0 | 0 |
| flow-extension-list | extension | 0 | 0 | 0 |
| flow-extension-logic | extension | 0 | 0 | 0 |
| flow-extension-math | extension | 0 | 0 | 0 |
| flow-extension-primitive | extension | 0 | 0 | 0 |
| flow-extension-text | extension | 0 | 0 | 0 |
| forms | plugin | 2 | 4 | 58 |
| gis | plugin | 4 | 4 | 92 |
| imperative | plugin | 2 | 4 | 40 |
| imperative-extension-control | extension | 0 | 0 | 0 |
| imperative-extension-effect | extension | 0 | 0 | 0 |
| imperative-extension-logic | extension | 0 | 0 | 0 |
| imperative-extension-math | extension | 0 | 0 | 0 |
| imperative-extension-text | extension | 0 | 0 | 0 |
| layout | plugin | 2 | 3 | 36 |
| lowpoly | plugin | 2 | 3 | 50 |
| mathematical | plugin | 2 | 3 | 38 |
| norm | plugin | 8 | 32 | 220 |
| norm-energy | plugin | 2 | 16 | 49 |
| norm-eurocode | plugin | 8 | 62 | 196 |
| norm-eurocode-materials | plugin | 6 | 46 | 147 |
| norm-eurocode-structural | plugin | 6 | 44 | 147 |
| note | plugin | 2 | 3 | 50 |
| playbook | plugin | 2 | 7 | 52 |
| playbook-module-procedural | extension | 1 | 6 | 29 |
| procedural | plugin | 4 | 12 | 142 |
| process | plugin | 2 | 2 | 58 |
| process-extension-concrete | extension | 0 | 0 | 0 |
| process-extension-metal | extension | 0 | 0 | 0 |
| process-extension-robotic | extension | 0 | 0 | 0 |
| process-extension-wood | extension | 0 | 0 | 0 |
| puzzle | plugin | 6 | 10 | 244 |
| raster | plugin | 2 | 4 | 36 |
| reasoning | plugin | 2 | 2 | 60 |
| remodel | plugin | 2 | 4 | 70 |
| sequence | plugin | 2 | 4 | 41 |
| shooting | plugin | 2 | 3 | 66 |
| sourcing | plugin | 2 | 5 | 48 |
| sourcing-module-beams | extension | 0 | 0 | 0 |
| sourcing-module-slabs | extension | 0 | 0 | 0 |
| sourcing-module-windows | extension | 0 | 0 | 0 |
| space | plugin | 5 | 7 | 142 |
| stdio | plugin | 2 | 4 | 34 |
| stdio-bim | plugin | 14 | 39 | 238 |
| stdio-binary | plugin | 10 | 20 | 170 |
| stdio-cad | plugin | 20 | 40 | 340 |
| stdio-image | plugin | 22 | 44 | 374 |
| stdio-media | plugin | 8 | 16 | 136 |
| stdio-mesh | plugin | 10 | 20 | 170 |
| stdio-office | plugin | 20 | 46 | 361 |
| stdio-pdf | plugin | 20 | 70 | 340 |
| stdio-semio | plugin | 38 | 76 | 646 |
| stdio-text | plugin | 16 | 32 | 272 |
| trinity | plugin | 4 | 11 | 79 |
| vcs | plugin | 2 | 3 | 43 |
| wfc | plugin | 10 | 16 | 225 |
| writer | plugin | 2 | 2 | 46 |
