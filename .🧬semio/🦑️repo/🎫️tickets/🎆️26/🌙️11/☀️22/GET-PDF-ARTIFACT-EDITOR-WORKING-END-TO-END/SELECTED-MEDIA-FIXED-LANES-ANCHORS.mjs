// 📎️ Stages the dedicated selected-media effect; mount with its producer, transport and consumers.
import {readFile,writeFile,mkdir,access} from 'node:fs/promises';
import {join,dirname} from 'node:path';
const root=process.cwd();
const changes=[
  {
    "f": "🧰️framework/🔨️modules/🎠️kernel/🦀️.rs",
    "a": "/// 🐚️ A typed side effect the guest emits toward the host",
    "b": "/// 🎯️ Identifies an exact selected attachment at its complete canonical revision.\n#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive)]\n#[serde(tag = \"kind\", rename_all = \"camelCase\", rename_all_fields = \"camelCase\", deny_unknown_fields)]\n#[value(tag = \"kind\", rename_all = \"camelCase\", rename_all_fields = \"camelCase\", deny_unknown_fields)]\npub enum SelectedMediaExportSelector {\n    Attachment { id: String, canonical_revision: [u8; 32] },\n}\n\n/// 🐚️ A typed side effect the guest emits toward the host"
  },
  {
    "f": "🧰️framework/🔨️modules/🎠️kernel/🦀️.rs",
    "a": "    /// 🖼️ Renders one or more icon-scene requests to images and downloads each.",
    "b": "    /// 📎️ Requests the host to download one exact selected attachment.\n    DownloadSelectedMediaExport {\n        port: String,\n        parent_document_id: String,\n        selector: SelectedMediaExportSelector,\n    },\n    /// 🖼️ Renders one or more icon-scene requests to images and downloads each."
  },
  {
    "f": "🧰️framework/🔨️modules/🎠️kernel/📤️return/🔤️json/🎠️kernel/🦀️.rs",
    "a": "semio_framework_value::native_json_codec!{\n#[borrowed_json(protocol=\"crate::projection::KernelJson\")]\n#[value(rename_all = \"camelCase\", rename_all_fields = \"camelCase\")]\npub enum Effect {",
    "b": "semio_framework_value::native_json_codec!{\n#[borrowed_json(protocol=\"crate::projection::KernelJson\")]\n#[value(tag = \"kind\", rename_all = \"camelCase\", rename_all_fields = \"camelCase\", deny_unknown_fields)]\npub enum SelectedMediaExportSelector { Attachment { id: String, canonical_revision: [u8; 32] } }\n}\nsemio_framework_value::native_json_codec!{\n#[borrowed_json(protocol=\"crate::projection::KernelJson\")]\n#[value(rename_all = \"camelCase\", rename_all_fields = \"camelCase\")]\npub enum Effect {"
  },
  {
    "f": "🧰️framework/🔨️modules/🎠️kernel/📤️return/🔤️json/🎠️kernel/🦀️.rs",
    "a": "    IconRenderExport {\n        items: Vec<IconRenderExportItem>,",
    "b": "    DownloadSelectedMediaExport {\n        port: String,\n        parent_document_id: String,\n        selector: SelectedMediaExportSelector,\n    },\n    IconRenderExport {\n        items: Vec<IconRenderExportItem>,"
  },
  {
    "f": "🧰️framework/🔨️modules/🎠️kernel/⚡️effect/🟦️.ts",
    "a": "  | { readonly iconRenderExport:",
    "b": "  | { readonly downloadSelectedMediaExport: { readonly port: string; readonly parentDocumentId: string; readonly selector: { readonly kind: \"attachment\"; readonly id: string; readonly canonicalRevision: readonly number[] } } }\n  | { readonly iconRenderExport:"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️schema/📜️effects.wit",
    "a": "  record download-media-export-effect {",
    "b": "  record selected-media-revision {\n    first: u64,\n    second: u64,\n    third: u64,\n    fourth: u64,\n  }\n  record selected-media-attachment-selector {\n    id: string,\n    canonical-revision: selected-media-revision,\n  }\n  variant selected-media-export-selector {\n    attachment(selected-media-attachment-selector),\n  }\n  record download-selected-media-export-effect {\n    port: string,\n    parent-document-id: string,\n    selector: selected-media-export-selector,\n  }\n  record download-media-export-effect {"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️schema/📜️effects.wit",
    "a": "    download-media-export(download-media-export-effect),",
    "b": "    download-media-export(download-media-export-effect),\n    download-selected-media-export(download-selected-media-export-effect),"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🧬️wit-bridge/🪢️bridge/🦀️.rs",
    "a": "        Effect::IconRenderExport { items } =>",
    "b": "        Effect::DownloadSelectedMediaExport { port, parent_document_id, selector } => {\n            let selector = match selector {\n                semio_framework::kernel::SelectedMediaExportSelector::Attachment { id, canonical_revision } => {\n                    if id.is_empty() || id.len() > 4096 { return Err(staging_fault(\"selected attachment identity exceeds its bound\")); }\n                    wit_effects::SelectedMediaExportSelector::Attachment(wit_effects::SelectedMediaAttachmentSelector { id, canonical_revision: wit_effects::SelectedMediaRevision { first: u64::from_be_bytes(canonical_revision[0..8].try_into().unwrap()), second: u64::from_be_bytes(canonical_revision[8..16].try_into().unwrap()), third: u64::from_be_bytes(canonical_revision[16..24].try_into().unwrap()), fourth: u64::from_be_bytes(canonical_revision[24..32].try_into().unwrap()) } })\n                }\n            };\n            wit::Effect::DownloadSelectedMediaExport(wit_effects::DownloadSelectedMediaExportEffect { port, parent_document_id, selector })\n        },\n        Effect::IconRenderExport { items } =>"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/📥️imports/🦀️.rs",
    "a": "        E::DownloadMediaExport(inner) =>",
    "b": "        E::DownloadSelectedMediaExport(inner) => {\n            let selector = match inner.selector {\n                wit_effects::SelectedMediaExportSelector::Attachment(value) => {\n                    if value.id.is_empty() || value.id.len() > 4096 { return Err(\"selected attachment identity or revision is invalid\".to_string()); }\n                    { let mut canonical_revision = [0; 32]; for (chunk, lane) in canonical_revision.chunks_exact_mut(8).zip([value.canonical_revision.first, value.canonical_revision.second, value.canonical_revision.third, value.canonical_revision.fourth]) { chunk.copy_from_slice(&lane.to_be_bytes()); } semio_framework::kernel::SelectedMediaExportSelector::Attachment { id: value.id, canonical_revision } }\n                }\n            };\n            K::DownloadSelectedMediaExport { port: inner.port, parent_document_id: inner.parent_document_id, selector }\n        },\n        E::DownloadMediaExport(inner) =>"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔗️wit-bindings/🔀️conversion/🦀️.rs",
    "a": "        E::DownloadMediaExport(inner) =>",
    "b": "        E::DownloadSelectedMediaExport(inner) => {\n            let selector = match inner.selector {\n                wit_effects::SelectedMediaExportSelector::Attachment(value) => {\n                    if value.id.is_empty() || value.id.len() > 4096 { return Err(PluginHostError::Plugin(\"selected attachment identity or revision is invalid\".to_string())); }\n                    { let mut canonical_revision = [0; 32]; for (chunk, lane) in canonical_revision.chunks_exact_mut(8).zip([value.canonical_revision.first, value.canonical_revision.second, value.canonical_revision.third, value.canonical_revision.fourth]) { chunk.copy_from_slice(&lane.to_be_bytes()); } semio_framework::kernel::SelectedMediaExportSelector::Attachment { id: value.id, canonical_revision } }\n                }\n            };\n            Effect::DownloadSelectedMediaExport { port: inner.port, parent_document_id: inner.parent_document_id, selector }\n        },\n        E::DownloadMediaExport(inner) =>"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🚪️io/🛂️authority/📤️return/🦀️.rs",
    "a": "        Effect::DownloadMediaExport(value)=>",
    "b": "        Effect::DownloadSelectedMediaExport(value)=>{text(&value.port,reserve)?;text(&value.parent_document_id,reserve)?;match &value.selector{effects::SelectedMediaExportSelector::Attachment(value)=>{if value.id.is_empty()||value.id.len()>4096{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,\"selected attachment identity or revision is invalid\"))}text(&value.id,reserve)}}},\n        Effect::DownloadMediaExport(value)=>"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📬️completion/♻️effects/🦀️.rs",
    "a": "    DownloadMediaExport(String, String, String, Option<String>),",
    "b": "    DownloadMediaExport(String, String, String, Option<String>),\n    DownloadSelectedMediaExport(String, String, semio_framework::kernel::SelectedMediaExportSelector),"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📬️completion/♻️effects/🦀️.rs",
    "a": "| Effect::OpenExternalUrl { .. } | Effect::SetPanel { .. } | Effect::DownloadMediaExport { .. }",
    "b": "| Effect::OpenExternalUrl { .. } | Effect::SetPanel { .. } | Effect::DownloadMediaExport { .. } | Effect::DownloadSelectedMediaExport { .. }"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📬️completion/♻️effects/🦀️.rs",
    "a": "            Effect::DownloadMediaExport { filename, mime_type, data, encoding } => Fields::DownloadMediaExport(filename, mime_type, data, encoding),",
    "b": "            Effect::DownloadMediaExport { filename, mime_type, data, encoding } => Fields::DownloadMediaExport(filename, mime_type, data, encoding),\n            Effect::DownloadSelectedMediaExport { port, parent_document_id, selector } => Fields::DownloadSelectedMediaExport(port, parent_document_id, selector),"
  },
  {
    "f": "🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🟦️.ts",
    "a": "/** 📤️ Decodes the packed IconRenderExport item envelope",
    "b": "/** 📎️ Decodes one exact attachment selector without lossy UTF-8 or revision conversion. */\nexport function wireDownloadSelectedMediaExport(effect: WireVariant): Extract<Effect, { readonly downloadSelectedMediaExport: unknown }> {\n  const value = effect.val as Record<string, unknown> | undefined;\n  const selector = value?.selector as { tag?: unknown; val?: unknown } | undefined;\n  const attachment = selector?.val as Record<string, unknown> | undefined;\n  const id = attachment?.id;\n  const revision = attachment?.canonicalRevision ?? attachment?.[\"canonical-revision\"];\n  const parentDocumentId = value?.parentDocumentId ?? value?.[\"parent-document-id\"];\n  if (selector?.tag !== \"attachment\" || typeof id !== \"string\" || id.length === 0 || typeof value?.port !== \"string\" || typeof parentDocumentId !== \"string\") throw new Error(\"selected-media.effect-invalid\");\n  for (let i = 0; i < id.length; i++) {\n    const unit = id.charCodeAt(i);\n    if (unit >= 0xd800 && unit <= 0xdbff) { const next = id.charCodeAt(++i); if (!(next >= 0xdc00 && next <= 0xdfff)) throw new Error(\"selected-media.id-invalid\"); }\n    else if (unit >= 0xdc00 && unit <= 0xdfff) throw new Error(\"selected-media.id-invalid\");\n  }\n  if (new TextEncoder().encode(id).length > 4096 || !revision || typeof revision !== \"object\") throw new Error(\"selected-media.effect-invalid\");\n  const lanes = revision as Record<string, unknown>;\n  const canonicalRevision: number[] = [];\n  for (const key of [\"first\", \"second\", \"third\", \"fourth\"]) {\n    const lane = lanes[key];\n    if (typeof lane !== \"bigint\" || lane < 0n || lane > 0xffffffffffffffffn) throw new Error(\"selected-media.effect-invalid\");\n    for (let shift = 56n; shift >= 0n; shift -= 8n) canonicalRevision.push(Number((lane >> shift) & 255n));\n  }\n  return { downloadSelectedMediaExport: { port: value.port, parentDocumentId, selector: { kind: \"attachment\", id, canonicalRevision } } };\n}\n\n/** 📤️ Decodes the packed IconRenderExport item envelope"
  },
  {
    "f": "🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🟦️.ts",
    "a": "    case \"download-media-export\":\n      return wireDownloadMediaExport(effect);",
    "b": "    case \"download-media-export\":\n      return wireDownloadMediaExport(effect);\n    case \"download-selected-media-export\":\n      return wireDownloadSelectedMediaExport(effect);"
  },
  {
    "f": "🧰️framework/📦️packages/🟦️typescript/🎭️actor/🖼️wire-turn/🟦️.ts",
    "a": "wireDownloadMediaExport, wireEffectToFriendly",
    "b": "wireDownloadMediaExport, wireDownloadSelectedMediaExport, wireEffectToFriendly"
  },
  {
    "f": "🧰️framework/🔨️modules/🎭️actor/📦️packages/🟦️typescript/🖼️wire-turn/🟦️.ts",
    "a": "wireDownloadMediaExport, wireEffectToFriendly",
    "b": "wireDownloadMediaExport, wireDownloadSelectedMediaExport, wireEffectToFriendly"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🪟️retained-ui-patch/🟦️.ts",
    "a": "import { wireDownloadMediaExport, wireEffectToFriendly",
    "b": "import { wireDownloadMediaExport, wireDownloadSelectedMediaExport, wireEffectToFriendly"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🪟️retained-ui-patch/🟦️.ts",
    "a": "    case \"download-media-export\":\n      return wireDownloadMediaExport(effect);",
    "b": "    case \"download-media-export\":\n      return wireDownloadMediaExport(effect);\n    case \"download-selected-media-export\":\n      return wireDownloadSelectedMediaExport(effect);"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🦀️.rs",
    "a": "Effect::DownloadMediaExport { .. } | Effect::IconRenderExport",
    "b": "Effect::DownloadMediaExport { .. } | Effect::DownloadSelectedMediaExport { .. } | Effect::IconRenderExport"
  },
  {
    "f": "🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🟦️.ts",
    "a": "  describe(\"attributed host effect delivery\", () => {",
    "b": "  describe(\"selected media effect wire\", () => {\n    const lanes = (bytes: readonly number[]) => Object.fromEntries([\"first\", \"second\", \"third\", \"fourth\"].map((key, index) => [key, bytes.slice(index * 8, index * 8 + 8).reduce((value, byte) => (value << 8n) | BigInt(byte), 0n)]));\n    it(\"matches the shared language-neutral fixture\", async () => {\n      const { readFile } = await import(\"node:fs/promises\");\n      const fixture = JSON.parse(await readFile(new URL(\"../../🎠️kernel/🧪️tests/🧫️fixtures/📎️selected-media/🔣️.json\", import.meta.url), \"utf8\"));\n      const selected = fixture.effect.downloadSelectedMediaExport;\n      expect(wireDownloadSelectedMediaExport({ tag: \"download-selected-media-export\", val: { port: selected.port, parentDocumentId: selected.parentDocumentId, selector: { tag: \"attachment\", val: { ...selected.selector, canonicalRevision: lanes(selected.selector.canonicalRevision) } } } })).toEqual(fixture.effect);\n    });\n    it(\"retains exact attachment authority and refuses malformed identities\", () => {\n      const val = { port: \"pdf.attachment\", parentDocumentId: \"doc-α\", selector: { tag: \"attachment\", val: { id: \"note-港\", canonicalRevision: lanes(Array.from({ length: 32 }, (_, i) => i)) } } };\n      const decoded = wireDownloadSelectedMediaExport({ tag: \"download-selected-media-export\", val });\n      expect(decoded).toEqual({ downloadSelectedMediaExport: { port: val.port, parentDocumentId: val.parentDocumentId, selector: { kind: \"attachment\", id: \"note-港\", canonicalRevision: Array.from({ length: 32 }, (_, i) => i) } } });\n      for (const id of [\"\", \"港\".repeat(1366), \"\\ud800\"]) expect(() => wireDownloadSelectedMediaExport({ tag: \"download-selected-media-export\", val: { ...val, selector: { tag: \"attachment\", val: { ...val.selector.val, id } } } })).toThrow();\n      for (const revision of [[], {}, { ...val.selector.val.canonicalRevision, first: -1n }, { ...val.selector.val.canonicalRevision, first: 1n << 64n }, { ...val.selector.val.canonicalRevision, first: 1 }]) expect(() => wireDownloadSelectedMediaExport({ tag: \"download-selected-media-export\", val: { ...val, selector: { tag: \"attachment\", val: { ...val.selector.val, canonicalRevision: revision } } } })).toThrow();\n      expect(() => wireDownloadSelectedMediaExport({ tag: \"download-selected-media-export\", val: { ...val, selector: { tag: \"other\", val: val.selector.val } } })).toThrow();\n    });\n  });\n  describe(\"attributed host effect delivery\", () => {"
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📬️completion/♻️retirement/🚫️refusal/🧬️schema/🔣️.json",
    "a": "        \"DownloadMediaExport\",\n        \"IconRenderExport\",",
    "b": "        \"DownloadMediaExport\",\n        \"DownloadSelectedMediaExport\",\n        \"IconRenderExport\","
  },
  {
    "f": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📬️completion/♻️retirement/🚫️refusal/🧪️tests/🧫️fixtures/🔣️.json",
    "a": "    \"DownloadMediaExport\",\n    \"IconRenderExport\",",
    "b": "    \"DownloadMediaExport\",\n    \"DownloadSelectedMediaExport\",\n    \"IconRenderExport\","
  },
  {
    "f": "🧰️framework/🔨️modules/🎠️kernel/🦀️.rs",
    "a": "#[path = \"🧪️tests/💡️service-operation/🦀️.rs\"]\nmod service_operation_tests;",
    "b": "#[path = \"🧪️tests/💡️service-operation/🦀️.rs\"]\nmod service_operation_tests;\n\n#[cfg(test)]\n#[path = \"🧪️tests/📎️selected-media/🦀️.rs\"]\nmod selected_media_effect_tests;"
  }
];
const created=[
  {
    "f": "🧰️framework/🔨️modules/🎠️kernel/🧪️tests/🧫️fixtures/📎️selected-media/🔣️.json",
    "body": "{\n  \"effect\": {\n    \"downloadSelectedMediaExport\": {\n      \"port\": \"pdf.attachment\",\n      \"parentDocumentId\": \"doc-α\",\n      \"selector\": {\n        \"kind\": \"attachment\",\n        \"id\": \"note-港\",\n        \"canonicalRevision\": [\n          0,\n          32,\n          0,\n          0,\n          0,\n          0,\n          0,\n          1,\n          128,\n          129,\n          130,\n          131,\n          132,\n          133,\n          134,\n          135,\n          136,\n          137,\n          138,\n          139,\n          140,\n          141,\n          142,\n          143,\n          144,\n          145,\n          146,\n          147,\n          148,\n          149,\n          150,\n          151\n        ]\n      }\n    }\n  }\n}\n"
  },
  {
    "f": "🧰️framework/🔨️modules/🎠️kernel/🧪️tests/📎️selected-media/🦀️.rs",
    "body": "use super::*;\nuse semio_framework_value::{FromValue, ToValue};\n\n#[test]\nfn selected_media_effect_matches_portable_and_serde_oracles() {\n    let fixture: serde_json::Value = serde_json::from_str(include_str!(\"../🧫️fixtures/📎️selected-media/🔣️.json\")).unwrap();\n    let value = &fixture[\"effect\"];\n    let oracle: Effect = serde_json::from_value(value.clone()).unwrap();\n    let input = semio_framework_pack_json::from_json_str::<DslValue>(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();\n    let actual = Effect::from_value(input).unwrap();\n    assert_eq!(actual, oracle);\n    assert_eq!(serde_json::to_value(Effect::from_value(actual.to_value()).unwrap()).unwrap(), *value);\n    let mut invalid = value.clone();\n    invalid[\"downloadSelectedMediaExport\"][\"selector\"][\"canonicalRevision\"] = serde_json::json!([0]);\n    assert!(serde_json::from_value::<Effect>(invalid.clone()).is_err());\n    let input = semio_framework_pack_json::from_json_str::<DslValue>(&invalid.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();\n    assert!(Effect::from_value(input).is_err());\n}\n"
  }
];
const updates=new Map();
for(const {f,a,b} of changes){const p=join(root,f),s=updates.has(p)?updates.get(p):await readFile(p,'utf8');if(s.split(a).length!==2)throw Error('anchor is not unique: '+f+' / '+a.slice(0,80));updates.set(p,s.replace(a,b))}
for(const {f} of created){try{await access(join(root,f));throw Error('new file already exists: '+f)}catch(error){if(error.code!=='ENOENT')throw error}}
if(process.argv.includes('--apply')){for(const [p,s] of updates)await writeFile(p,s);for(const {f,body} of created){const p=join(root,f);await mkdir(dirname(p),{recursive:true});await writeFile(p,body)}}else console.log('validated '+changes.length+' anchors in '+updates.size+' files and '+created.length+' new paths; no files changed');
