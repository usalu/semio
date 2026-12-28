# CAD Building STEP profile and quantities

## Installed Pages and current source

The installed checkout advertises `9069a1f237f0` and uses a packed native CAD guest. The latest camera diagnostic is `d1ee7e76a077` with the same carried guest. Both packed releases contain Building typologies and interactions in `cad-assets/🏗️modelDefinitions/🏢️aec.building`. Their source JS contains Building extension module directory names but neither packed release has a version-scoped extension module directory or the Building registration map in the JS. This is static artifact inspection, with no browser launch or compilation.

The current CAD dev entry `✏️s/🧑‍💻dev/🎭️variants/📐️cad/🚀️entry/🟦️.ts` calls `installCadContributionsReceiverV1(window)`. In the CAD editor TypeScript runtime, `syncCadComputerContributions` checks the `cad.computer` topic, recipient app `cad-play`, and plugin/module pair, then invokes the local TypeScript `register()` hook. The Building hook registers the `aec.building` STEP profile, with singular/plural names for building parts and a slab fallback for its TypeScript API. Energy and Structure use separate module IDs and have their own computer registrars. The current native extension publishes the same Building profile data through `cad.computer` and offers a distinct pack-bound inference containing only `buildingModelPresent` and `storeyCount`.

## Native file and display route

`🚪️io/📥️import-objects/🦀️.rs:343–407` parses STEP solid names, direct `PRESENTATION_LAYER_ASSIGNMENT` membership and colors. Each part keeps the kernel’s topology in metres. After the parser, `🚪️io/🦀️.rs:599–604` represents each imported solid as `ElementClass::Other { name: "spatial.shape.imported" }`. Both the paged picker and inline command converge in `✏️editor/🎮️commands/📥️io/🦀️.rs:60`; its transform binds or creates the source layer and preserves the element’s original class. `CadConfigMutation::SetContributions` stores the contribution JSON after calling the native validator. No existing import consumer reads the accepted profile. Sending the browser hook alone therefore cannot classify native STEP imports.

The minimal native integration is the common object-import emission, where the renderer already has the source presentation layer, the addressed pane and the config snapshot that received OS contributions. `CadPaneId::model_definition_id()` identifies Building as `aec.building`. The app’s own construction path represents exact typology IDs as `ElementClass::Other { name: typology }` and reconstructs the Inspector value from the same name. That representation also avoids conflating the Building roof with the model’s generic roof class, which maps to the Energy typology.

Building model assets declare no aggregate quantity/stat computer. `✏️editor/📌️panels/🔍️inspection/🦀️.rs` already displays selected length/area/volume, surface area and bounds from native geometry, plus a model and typology census where implemented. Building placement interactions also show transient authoring measures. The Building window’s live chrome carries projection, scene presentation and selection controls. Treat a future Building quantity takeoff as its own authored computation over the composed data. It does not need to be invented to enable this profile.

Current contract for the narrow native implementation is STEP only, exact Building contributor and pane, matching normalized source presentation-layer name. Preserve imported names, colors, layer binding and topology. Keep inactive or unmapped solids as `spatial.shape.imported`, including similar-looking layer names and imports in the other panes.

## Implementation and verification

The Building TS registry and native extension now read the same authored `🧩️extensions/🏢️aec-building/🧬️schema/step-import-profile.json`. Both static descriptor contribution entries already match that data. The common native import emission reads the accepted roster from the inline config snapshot or the picked file job’s retained config. It matches STEP, Building pane, the exact `cad-extension-aec-building` and `aec-building` IDs, and the `aec.building` profile. Only the exact case-folded and trimmed layer key writes a typology. That write replaces the object class and leaves the existing layer, name, color and geometry on the same object. The native fallback is the existing imported class; TypeScript’s existing public slab fallback remains in its shared profile.

The authored profile contract and neutral cases live with the Building extension. SQLite run `20261228T032138283Z-98993-e9659z` passed all 15 cases and matched both descriptor entries to the shared data. Ajv validated the JSON schema and refused a foreign typology in `20261228T032138285Z-98992-5bnwou`. Tree-sitter parsed all five touched Rust sources in `20261228T032220319Z-1186-5iq1l7`. Exact source SHA-256 inventory is `20261228T032121829Z-98311-9uh6bt`. The unrun native regression is `native_step_profiles_apply_to_the_addressed_building_pane` in the `semio-s-artifact-cad-cad-commands` library. No Cargo or browser job was started.

One packaging condition remains independent of this implementation. The generated Dev catalogue `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🧩️plugins/🟦️.ts` has an empty `EXTENSION_TARGETS` in both the current live source and the captured rc5 source used by the private renderer. The separate `COMPONENT_MODULE_DIRECTORIES` contains the extension’s folder name. The catalogue composer only admits `PLUGIN_BUILD_TARGETS` plus `EXTENSION_TARGETS`. The root CAD composition declares consumption of `cad.computer` but has no embedded Building extension. A Pages candidate needs the catalogue extension target and its native distribution asset before the shell can install the declared contribution. The existing STEP round-trip in Shape cannot cover that integration.

## Exact browser gate

The optional `building-step` gate runs the new test against a loopback-served packed candidate. The existing `step` gate remains the independent file round-trip test. Pass both names to run them in sequence after preparing an extension-enabled candidate.

```sh
repo tools exec --light bun -- "./$ticket/production/qualify-candidate.mjs" "$stage" "$release" "$core" step building-step
```

The test validates the exact packed release, entry and manifest hashes, then observes the Building extension’s normal native module request. It uses the public workspace dock tabs and File Import control, checks a trusted click and exact chosen bytes, and waits for one new object while preserving every earlier object ID in that pane. The true browser picks are:

| Destination | Presentation layer | Artifact and Inspector typology |
| --- | --- | --- |
| Building | `Walls` | `Wall` |
| Building | `STEP Witness Reference` | `spatial.shape.imported` |
| Shape | `Walls` | `spatial.shape.imported` |

The witness selects each exact new Artifact ID by focused Enter, asserts its selection in the destination viewport and Artifact ARIA, and reads that object’s imported name, typology and layer from the Inspector. The inactive-extension case is covered by the native fixture. The browser Shape case uses the same known layer while Building remains installed.

All three files are generated in memory from CAD’s existing `📦️base.step` admission fixture. Only the single solid label and presentation-layer entity differ. OpenCASCADE independently read all three variants as one solid with identical positive volume (1,000 mm³) in `20261228T032916745Z-21701-bpwo51`. All driver and runner syntax checks passed. This is a ready gate, with browser execution pending the extension-enabled package and Chrome capacity.
