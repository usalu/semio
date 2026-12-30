import fs from "node:fs";
const file = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/🎛️handle-doors/🦀️.rs";
const changes = [
  [
    "    let mut bytes = Vec::with_capacity(total as usize);\n    loop {\n        if cancelled() {\n            return Err(\"media-export.cancelled\".into());\n        }\n        let chunk = take_media_export_chunk(client, instance, handle).await?;\n        bytes.extend_from_slice(&chunk.data);\n        progress(bytes.len() as u64, total, \"\");\n        if bytes.len() as u64 > total {\n            return Err(\"media-export.overrun\".into());\n        }\n        if chunk.terminal {\n            return if bytes.len() as u64 == total { Ok((bytes, mime_type)) } else { Err(\"media-export.incomplete\".into()) };\n        }\n        semio_framework_async::yield_once().await;\n    }\n}",
    "    let mut bytes = Vec::new();\n    bytes.try_reserve_exact(total as usize).map_err(|_| ProgramFault::from(\"media-export.allocation-failed\"))?;\n    loop {\n        if cancelled() {\n            return Err(\"media-export.cancelled\".into());\n        }\n        let chunk = take_media_export_chunk(client, instance, handle).await?;\n        let terminal = complete_media_export_page(&mut bytes, total as usize, &chunk.data, chunk.terminal)?;\n        progress(bytes.len() as u64, total, \"\");\n        if terminal {\n            return Ok((bytes, mime_type));\n        }\n        semio_framework_async::yield_once().await;\n    }\n}\n\nfn complete_media_export_page(bytes: &mut Vec<u8>, total: usize, page: &[u8], terminal: bool) -> Result<bool, ProgramFault> {\n    if page.len() > semio_plugin::ArtifactOutputChunks::CHUNK_BYTES {\n        return Err(\"media-export.page-too-large\".into());\n    }\n    if page.is_empty() && !terminal {\n        return Err(\"media-export.empty-page\".into());\n    }\n    let next = bytes.len().checked_add(page.len()).filter(|next| *next <= total)\n        .ok_or_else(|| ProgramFault::from(\"media-export.overrun\"))?;\n    if terminal && next != total {\n        return Err(\"media-export.incomplete\".into());\n    }\n    bytes.extend_from_slice(page);\n    Ok(terminal)\n}"
  ]
];
let source = fs.readFileSync(file, "utf8");
for (const [before, after] of changes) {
    if (source.split(before).length !== 2) throw Error("native media page bounds anchor absent or ambiguous");
    source = source.replace(before,after);
}
if (process.argv.includes("--apply")) fs.writeFileSync(file,source);
