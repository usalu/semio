import fs from "node:fs";
const file = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🚪️io/🎛️operation/🧪️tests/🐎️wasmtime/🦀️.rs";
const fixture = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🚪️io/🎛️operation/🧪️tests/🧫️fixtures/🐎️wasmtime/returns.json";
let source = fs.readFileSync(file, "utf8");
const changes = [
  ["return_types::{reactor,codec,types,pure}", "return_types::{reactor,codec,types,pure,effects}"],
  [" let turn=reactor::TurnResult", " let mut turn=reactor::TurnResult"],
  [" let mut calls=0;let refused=return_walk::walk_document_pair", "\n let selected=&fixture[\"selectedAttachment\"];\n let fields=[\"port\",\"parentDocumentId\",\"attachmentId\"].map(|name| selected[name].as_str().unwrap().to_owned());\n let pointers=fields.each_ref().map(|value|value.as_ptr());\n let [port,parent_document_id,id]=fields;\n let revision=selected[\"revision\"].as_str().unwrap();\n let [first,second,third,fourth]=std::array::from_fn(|index| u64::from_str_radix(&revision[index*16..index*16+16],16).unwrap());\n turn.effects.push(effects::Effect::DownloadSelectedMediaExport(effects::DownloadSelectedMediaExportEffect{port,parent_document_id,selector:effects::SelectedMediaExportSelector::Attachment(effects::SelectedMediaAttachmentSelector{id,canonical_revision:effects::SelectedMediaRevision{first,second,third,fourth}})}));\n turn.presence.clear();\n turn.status=reactor::TurnStatus::Idle;\n turn.command_ingress.fault.clear();\n let mut requests=Vec::new();\n return_walk::walk_turn(&turn,&mut|kind,count|{requests.push((kind,count));Ok(())}).unwrap();\n let expected=serde_json::from_value::<Vec<usize>>(selected[\"expectedStringBytes\"].clone()).unwrap();\n let mut allocation=vec![(pure::OperationReturnAllocation::EffectList,1)];\n allocation.extend(expected.into_iter().map(|extent|(pure::OperationReturnAllocation::StringBytes,extent)));\n assert_eq!(requests,allocation);\n for denied in 0..allocation.len(){\n   let mut seen=0;\n   let refused=return_walk::walk_turn(&turn,&mut|kind,count|{\n     assert_eq!((kind,count),allocation[seen]);\n     let fail=seen==denied; seen+=1;\n     if fail{Err(ValueError::literal(ValueRefusalKind::Canceled,\"selected attachment return admission canceled\"))}else{Ok(())}\n   }).unwrap_err();\n   assert_eq!(refused.kind,ValueRefusalKind::Canceled);\n   assert_eq!(seen,denied+1);\n }\n let effects::Effect::DownloadSelectedMediaExport(effect)=&turn.effects[0]else{panic!(\"selected effect retained\")};\n let effects::SelectedMediaExportSelector::Attachment(selector)=&effect.selector;\n assert_eq!([effect.port.as_ptr(),effect.parent_document_id.as_ptr(),selector.id.as_ptr()],pointers);\n let mut calls=0;let refused=return_walk::walk_document_pair"],
];
for (const [before, after] of changes) {
  if (source.split(before).length !== 2) throw Error("selected return test anchor absent or ambiguous");
  source = source.replace(before,after);
}
const current = fs.readFileSync(fixture, "utf8");
const body = JSON.parse(current);
if (Object.hasOwn(body,"selectedAttachment")) throw Error("attachment return fixture already exists");
const selectedAttachment = {port:"attachment-bytes",parentDocumentId:"親-🙂",attachmentId:"証拠",revision:"ff0101010101010180000000000000ff010000000000007f0000000000000000",expectedStringBytes:[16,8,6]};
const end = current.lastIndexOf("}");
if (end < 0 || current.slice(end+1).trim()) throw Error("invalid return fixture close");
const inserted = current.slice(0,end).trimEnd() + ",\n  \"selectedAttachment\": " + JSON.stringify(selectedAttachment) + "\n" + current.slice(end);
JSON.parse(inserted);
if (process.argv.includes("--apply")) {
  fs.writeFileSync(file,source);
  fs.writeFileSync(fixture,inserted);
}
