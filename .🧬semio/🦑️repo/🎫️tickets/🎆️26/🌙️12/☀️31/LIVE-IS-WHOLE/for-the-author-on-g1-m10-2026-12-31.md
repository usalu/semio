# 🧊️ For the author of the glTF work on g1-m10

`omittedOpaqueGlbChunks` is **required** when a snapshot is read. Please do not put `gltfWireDefault(gltfWireBoolean, () => false)` back into `🧬️schema/📸️snapshot/🟦️.ts` or `🚪️io/📝️text/📸️snapshot/🔣️json/🟦️.ts`; it must be `gltfWireRequired(gltfWireBoolean)`. The JSON schema lists the field under `required`, GraphQL says `Boolean!`, and `🧪️tests/opaque-provenance.test.ts` expects an error when it is missing. Decided by the coordinating session on 31 December.

Four of your files were refused because g1-m21 had changed the same ones. `gltf-opaque-count-merged-stage` brings your text back in `wire-source`, `file-work` and `scene-assembly/package`: the names `opaque_count` and `read_glb_document` stay as you wrote them. Your other eight refused files differ from live only in spaces and trailing commas.

## Lists in which your new mutation is still missing

`change-omitted-opaque-glb-chunks` was not registered, so glTF did not compile on live. Added for you in the stages: `🔣️taxonomy.json` with its projection `🔣️mutation-authority.json`, the mirror of `🔤️primitive/🔗️bind`, and the TypeScript text reader (`🚪️io/📝️text/🧬️mutations/🟦️.ts` with `📃️document/🧩️omitted-glb/🟦️.ts`).

Your two other document mutations stand in these places too, and this one does not. Nothing fails there by reading; please decide whether it belongs in them:

- `✏️editor/🧭️edit-rules/🦀️.rs`
- `🏭️generator/🧥️recipes-skin-animation-and-resources/🟦️.ts`
- `🔮️oracles/🎨️asset-and-material-resource-kinds/🦀️.rs` and `🔮️oracles/🧭️dispatch-and-projection/🦀️.rs`
- `🧬️schema/🧬️mutations/🧪️tests/🔁️inverse-property/🦀️.rs`
- the asset subset `🪪️asset`: its oracles, its mutation test, and its lists of mutations (GraphQL, JSON schema, Protobuf, TypeScript)
