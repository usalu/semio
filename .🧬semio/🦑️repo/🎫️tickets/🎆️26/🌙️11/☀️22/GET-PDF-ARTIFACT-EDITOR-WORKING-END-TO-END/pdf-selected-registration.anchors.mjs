import { readFile, writeFile } from "node:fs/promises";
const edits = [
  [
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/💾️native-save/🦀️.rs",
    "pub mod producer;",
    "pub mod producer;\n#[path = \"📎️attachment-producer.rs\"]\npub mod attachment_producer;\n#[path = \"📎️attachment-job.rs\"]\npub mod attachment_job;\n#[path = \"📎️attachment-factory.rs\"]\npub mod attachment_factory;"
  ],
  [
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🦀️.rs",
    "native_media_export: { factory: semio_s_artifact_stdio_pdf_native_save::factory::PdfNativeExportFactory<semio_plugin::EditorApp<Self>>, io: semio_s_artifact_stdio_pdf_native_save::factory::app_io, build: semio_s_artifact_stdio_pdf_native_save::job::PdfGraphSaveJob::<semio_plugin::EditorApp<Self>>::admit_original }",
    "native_media_export: { factory: semio_s_artifact_stdio_pdf_native_save::attachment_factory::PdfEditorExportFactory<semio_plugin::EditorApp<Self>>, io: semio_s_artifact_stdio_pdf_native_save::attachment_factory::editor_io, build: semio_s_artifact_stdio_pdf_native_save::attachment_factory::admit_editor_export::<semio_plugin::EditorApp<Self>> }"
  ],
  [
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🦀️.rs",
    "    fn fault_notices() ->",
    "    fn requires_media_export_selection(port: &str) -> bool { port == semio_s_artifact_stdio_pdf_native_save::attachment_producer::PORT }\n\n    fn fault_notices() ->"
  ],
  [
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🦀️.rs",
    "    semio_s_artifact_stdio_pdf_native_save::factory::declare_native_save(&mut definition);",
    "    semio_s_artifact_stdio_pdf_native_save::factory::declare_native_save(&mut definition);\n    definition.io = semio_s_artifact_stdio_pdf_native_save::attachment_factory::editor_io();"
  ],
  [
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/👁️viewer/🦀️.rs",
    "        semio_s_artifact_stdio_pdf_view_lane::register_reader::<Self>(registry)",
    "        semio_s_artifact_stdio_pdf_view_lane::register_reader::<Self>(registry)?;\n        let controller = registry.controller_id().to_string();\n        registry.register(semio_s_artifact_stdio_pdf_native_save::attachment_factory::PdfAttachmentExportFactory::<semio_plugin::ViewerApp<Self>>::new(&controller))"
  ],
  [
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/👁️viewer/🦀️.rs",
    "    fn bounded_first_step_tool_proofs() ->",
    "    fn io() -> Option<semio_plugin::AppIo> { Some(semio_s_artifact_stdio_pdf_native_save::attachment_factory::attachment_io()) }\n\n    fn requires_media_export_selection(port: &str) -> bool { port == semio_s_artifact_stdio_pdf_native_save::attachment_producer::PORT }\n\n    fn build_media_export_job(request: &mut Option<semio_plugin::ArtifactMediaExportJobRequest<semio_plugin::ViewerApp<Self>>>, body: &mut Option<Box<dyn semio_plugin::ArtifactReservedJob + Send>>, construction: &mut semio_plugin::MediaConstruction, cx: &mut semio_plugin::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {\n        semio_s_artifact_stdio_pdf_native_save::attachment_job::PdfAttachmentJob::<semio_plugin::ViewerApp<Self>>::admit_original(request, body, construction, cx)\n    }\n\n    fn bounded_first_step_tool_proofs() ->"
  ],
  [
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/👁️viewer/🦀️.rs",
    "    page::install_object_interaction(&mut definition);",
    "    definition.io = semio_s_artifact_stdio_pdf_native_save::attachment_factory::attachment_io();\n    page::install_object_interaction(&mut definition);"
  ],
  [
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🧰️kit/🧾️pdf17/🦀️.rs",
    "        bounded_native: true\n    }",
    "        bounded_native: true,\n        native_media_export: { factory: semio_s_artifact_stdio_pdf_native_save::attachment_factory::PdfAttachmentExportFactory<semio_plugin::EditorApp<Self>>, io: semio_s_artifact_stdio_pdf_native_save::attachment_factory::attachment_io, build: semio_s_artifact_stdio_pdf_native_save::attachment_job::PdfAttachmentJob::<semio_plugin::EditorApp<Self>>::admit_original }\n    }"
  ],
  [
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🧰️kit/🧾️pdf17/🦀️.rs",
    "    fn fault_notices() ->",
    "    fn requires_media_export_selection(port: &str) -> bool { port == semio_s_artifact_stdio_pdf_native_save::attachment_producer::PORT }\n\n    fn fault_notices() ->"
  ],
  [
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🧰️kit/🧾️pdf17/🦀️.rs",
    "    definition.commands.retain(|command| command.id != \"insert-image\");",
    "    definition.io = semio_s_artifact_stdio_pdf_native_save::attachment_factory::attachment_io();\n    definition.commands.retain(|command| command.id != \"insert-image\");"
  ],
  [
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/🧪️tests/🔬️pdf-snapshot-value/📦️packages/🦀️rust/Cargo.toml",
    "semio-s-artifact-stdio-pdf-view-lane = { path = \"../../../../../../✏️editor/🫧️transient/📦️packages/🦀️rust\" }",
    "semio-s-artifact-stdio-pdf-view-lane = { path = \"../../../../../../✏️editor/🫧️transient/📦️packages/🦀️rust\" }\nsemio-s-artifact-stdio-pdf-native-save = { path = \"../../../../../../✏️editor/💾️native-save/📦️packages/🦀️rust\" }"
  ]
];
const files = new Map();
for (const [file, before, after] of edits) {
  const old = files.get(file) ?? await readFile(file, "utf8");
  const at = old.indexOf(before);
  if (at < 0 || old.indexOf(before, at + before.length) !== -1) throw new Error("anchor missing or ambiguous: " + file + " :: " + before);
  files.set(file, old.slice(0, at) + after + old.slice(at + before.length));
}
if (process.argv.includes("--apply")) {
  for (const [file, value] of files) await writeFile(file, value);
  console.log("Applied " + files.size + " guarded PDF registration files");
} else console.log("Checked " + edits.length + " guarded anchors in " + files.size + " PDF files; no files changed");
