import fs from "node:fs";
const file = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🧬️wit-bridge/🪢️bridge/🦀️.rs";
const edits = [
  [
    "|result| kernel_turn_result_to_wit(result, budget), |_, prepared| prepared, identity,cx",
    "|result| kernel_turn_result_to_wit(result, budget), publish_wit_turn, identity,cx"
  ],
  [
    "fn kernel_turn_result_to_wit(",
    "struct PreparedWitTurn(semio_plugin_abi::wasip2::exports::semio::framework::reactor::TurnResult);\n\nfn selected_wit_effect(port: String, parent_document_id: String, id: String, revision: [u8; 32]) -> semio_plugin_abi::wasip2::exports::semio::framework::reactor::Effect {\n    use semio_plugin_abi::wasip2::exports::semio::framework::reactor as wit;\n    let [first, second, third, fourth] = std::array::from_fn(|index| {\n        let start = index * 8;\n        u64::from_be_bytes(revision[start..start + 8].try_into().unwrap())\n    });\n    let selector = wit_effects::SelectedMediaExportSelector::Attachment(wit_effects::SelectedMediaAttachmentSelector {\n        id,\n        canonical_revision: wit_effects::SelectedMediaRevision { first, second, third, fourth },\n    });\n    wit::Effect::DownloadSelectedMediaExport(wit_effects::DownloadSelectedMediaExportEffect { port, parent_document_id, selector })\n}\n\nfn admit_selected_wit_effect(port: &str, parent_document_id: &str, id: &str) -> Result<(), semio_framework::Fault> {\n    if [port, parent_document_id, id].iter().any(|value| value.is_empty() || value.len() > 4096) {\n        return Err(staging_fault(\"selected attachment export metadata exceeds its bound\"));\n    }\n    Ok(())\n}\n\nfn publish_wit_turn(result: semio_framework::kernel::TurnResult, mut prepared: PreparedWitTurn) -> semio_plugin_abi::wasip2::exports::semio::framework::reactor::TurnResult {\n    use semio_framework::kernel::SelectedMediaExportSelector;\n    debug_assert_eq!(result.effects.len(), prepared.0.effects.len());\n    for (effect, destination) in result.effects.into_iter().zip(&mut prepared.0.effects) {\n        if let Effect::DownloadSelectedMediaExport {\n            port,\n            parent_document_id,\n            selector: SelectedMediaExportSelector::Attachment { id, canonical_revision },\n        } = effect {\n            *destination = selected_wit_effect(port, parent_document_id, id, canonical_revision);\n        }\n    }\n    prepared.0\n}\n\nfn kernel_turn_result_to_wit("
  ],
  [
    ") -> Result<semio_plugin_abi::wasip2::exports::semio::framework::reactor::TurnResult, semio_framework::Fault> {\n    use semio_plugin_abi::wasip2::exports::semio::framework::reactor as wit;\n    Ok(wit::TurnResult {",
    ") -> Result<PreparedWitTurn, semio_framework::Fault> {\n    use semio_plugin_abi::wasip2::exports::semio::framework::reactor as wit;\n    use semio_framework::kernel::SelectedMediaExportSelector;\n    Ok(PreparedWitTurn(wit::TurnResult {"
  ],
  [
    "            Effect::ClipboardWrite { fragment } => Ok(kernel_clipboard_write_to_wit(fragment)),\n            _ => kernel_effect_to_wit(effect.clone()),",
    "            Effect::ClipboardWrite { fragment } => Ok(kernel_clipboard_write_to_wit(fragment)),\n            Effect::DownloadSelectedMediaExport { port, parent_document_id, selector: SelectedMediaExportSelector::Attachment { id, canonical_revision } } => {\n                admit_selected_wit_effect(port, parent_document_id, id)?;\n                Ok(selected_wit_effect(String::new(), String::new(), String::new(), *canonical_revision))\n            }\n            _ => kernel_effect_to_wit(effect.clone()),"
  ],
  [
    "        ui_patch_receipt: result.ui_patch_receipt.map(kernel_patch_receipt_to_wit),\n    })",
    "        ui_patch_receipt: result.ui_patch_receipt.map(kernel_patch_receipt_to_wit),\n    }))"
  ]
];
const fixed = fs.readFileSync(new URL("SELECTED-MEDIA-FIXED-LANES-ANCHORS.mjs", import.meta.url), "utf8");
const fixedEdits = JSON.parse(fixed.split("const changes=[")[1].split("\n];")[0].replace(/^/,"[") + "\n]");
const branch = fixedEdits.find(edit => edit.f === file && edit.b.includes("wit_effects::SelectedMediaRevision"));
if (!branch) throw Error("missing fixed-lane selected branch");
const before = branch.b.split("        Effect::IconRenderExport")[0];
const moved = `        Effect::DownloadSelectedMediaExport { port, parent_document_id, selector: semio_framework::kernel::SelectedMediaExportSelector::Attachment { id, canonical_revision } } => {
            admit_selected_wit_effect(&port, &parent_document_id, &id)?;
            selected_wit_effect(port, parent_document_id, id, canonical_revision)
        },
`;
edits.push([before,moved]);
let source = fs.readFileSync(file, "utf8");
for (const [from,to] of edits) {
    const index = source.indexOf(from);
    if (index < 0 || source.indexOf(from, index + from.length) >= 0) throw Error("selected WIT move anchor absent or ambiguous: " + from.slice(0,100));
    source = source.slice(0,index) + to + source.slice(index + from.length);
}
if (process.argv.includes("--apply")) fs.writeFileSync(file, source);
console.log("Prepared selected WIT fields move after publication admission");
