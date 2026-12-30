const fs = require("node:fs");
const path = require("node:path");
const [editor] = process.argv.slice(2);
const files = new Map();
function replace(name, before, after) {
  const full = path.join(editor, name);
  const old = files.get(full) ?? fs.readFileSync(full, "utf8");
  if (old.split(before).length !== 2) throw Error("Source changed: " + name + " / " + before.slice(0, 68));
  files.set(full, old.replace(before, after));
}
const report = "🖼️page/🔭️view/🆚️compare/🦀️.rs";
replace(report, "    pub active: Option<usize>,\n}\n", `    pub active: Option<usize>,
    source: Option<CompareReportSource>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CompareReportSource {
    instance: u32,
    document: String,
    revision: [u8; 32],
}
`);
replace(report, "        Self { changes, omitted, active: None }", "        Self { changes, omitted, active: None, source: None }");
replace(report, '        json!({ "changes": changes, "omitted": self.omitted, "active": self.active }).to_string()',
`        let source = self.source.as_ref().map(|source| json!({ "instance": source.instance, "document": source.document, "revision": source.revision }));
        json!({ "changes": changes, "omitted": self.omitted, "active": self.active, "source": source }).to_string()`);
replace(report, '        Some(Self { changes, omitted: number(value.get("omitted")?)?, active })',
`        let source = if let Some(source) = value.get("source").filter(|source| !source.is_null()) {
            let instance = u32::try_from(source.get("instance")?.as_u64()?).ok()?;
            let document = source.get("document")?.as_str().filter(|document| !document.is_empty())?.to_owned();
            let bytes = source.get("revision")?.as_array()?;
            let mut revision = [0; 32];
            if bytes.len() != revision.len() { return None; }
            for (slot, byte) in revision.iter_mut().zip(bytes) { *slot = u8::try_from(byte.as_u64()?).ok()?; }
            Some(CompareReportSource { instance, document, revision })
        } else { None };
        Some(Self { changes, omitted: number(value.get("omitted")?)?, active, source })`);
replace(report, "    /// 📍️ The current page a change shows on;", `    /// 🪪️ Binds a completed report to the original owner that supplied the live PDF.
    pub fn bind_source(&mut self, operation: &semio_plugin::AppOperationContext) {
        self.source = Some(CompareReportSource { instance: operation.app_instance_id, document: operation.parent_document_id.clone(), revision: operation.canonical_base_revision });
    }

    /// 🔒️ Admits a report only to the same committed document and full canonical revision.
    pub fn belongs_to(&self, instance: u32, document: &str, revision: [u8; 32]) -> bool {
        !document.is_empty() && self.source.as_ref().is_some_and(|source| {
            source.instance == instance && source.document == document && source.revision == revision
        })
    }

    /// 📍️ The current page a change shows on;`);
const producer = "🖼️page/🆚️compare/🦀️.rs";
replace(producer, `/// 🆚️ The comparison in one turn, for editors without a retained worker.
pub fn compare_document(snapshot: &PdfSnapshot, payload: &str) -> Result<CompareReport, Fault> {
    let mut job = CompareJob::new(payload);
    loop {
        if let Some(report) = job.advance(snapshot, None)? {
            return Ok(report);
        }
    }
}

`, "");
replace(producer, "pub fn show_comparison_effect", "fn show_comparison_effect");
replace(producer, '            Some(report) => Ok(ArtifactCommandWorkStep::Complete(semio_plugin::Emit { effects: vec![show_comparison_effect(&report)], ..Default::default() })),',
`            Some(mut report) => {
                report.bind_source(input.operation);
                Ok(ArtifactCommandWorkStep::Complete(semio_plugin::Emit { effects: vec![show_comparison_effect(&report)], ..Default::default() }))
            }`);
replace("🖼️page/🎬️actions/🦀️.rs", `        "compare-document" => {
            let value: Value = serde_json::from_str(payload).map_err(|error| fault(error.to_string()))?;
            let report = compare_document(snapshot, value.get("text").and_then(Value::as_str).unwrap_or(""))?;
            Ok(semio_plugin::Emit { effects: vec![show_comparison_effect(&report)], ..Default::default() })
        }
`, '        "compare-document" => Err(Fault::from("pdf-compare-requires-retained-work")),\n');
const work = "🫧️transient/🧵️work/🦀️.rs";
replace(work, "/// 🔁️ Asks the host to dispatch the admitted cursor for the next search slice.",
`/// 🔒️ Returns the comparison for the exact document revision being rendered or addressed.
fn current_comparison(text: &str, source: Option<page::DocumentIndexSource<'_>>) -> Option<page::CompareReport> {
    let source = source?;
    page::CompareReport::decode(text).filter(|report| report.belongs_to(source.instance, source.document, source.revision))
}

/// 🔁️ Asks the host to dispatch the admitted cursor for the next search slice.`);
replace(work, "            let sheet = page::PageSheet::of(&page_model, &current);\n            let selected = input.interaction.selection.get(page::OBJECT_DOMAIN)",
`            match &intent {
                ViewIntent::ShowComparison(text) if !text.is_empty() && current_comparison(text, index_source).is_none() => return forwarded(Vec::new()),
                ViewIntent::GoToChange(_) if current_comparison(&current.comparison, index_source).is_none() => return forwarded(Vec::new()),
                _ => {}
            }
            let sheet = page::PageSheet::of(&page_model, &current);
            let selected = input.interaction.selection.get(page::OBJECT_DOMAIN)`);
replace(work, "                if let Some(report) = page::CompareReport::decode(&view.comparison) {",
"                if let Some(report) = current_comparison(&view.comparison, index_source) {");
replace(work, '        page::COMPARE_BODY_KEY => page::render_compare(&transient.map(view_state).unwrap_or_default().comparison, &semio_plugin::TreeWindows::for_body(view_model, body_key), controller, locale, compare_pending),',
`        page::COMPARE_BODY_KEY => {
            let comparison = transient.map_or("", |transient| transient.comparison.as_str());
            let report = current_comparison(comparison, index_source);
            page::render_compare(report.as_ref(), &semio_plugin::TreeWindows::for_body(view_model, body_key), controller, locale, compare_pending, !comparison.is_empty() && report.is_none())
        }`);
const panel = "🖼️page/🗂️panels/🦀️.rs";
replace(panel, "pub fn render_compare(comparison: &str, windows: &TreeWindows<'_>, controller_id: &str, locale: Locale, pending: bool)",
"pub fn render_compare(report: Option<&CompareReport>, windows: &TreeWindows<'_>, controller_id: &str, locale: Locale, pending: bool, stale: bool)");
replace(panel, "    let report = CompareReport::decode(comparison);\n", "");
replace(panel, '    if report.is_some() {\n        actions.push(item("pdf-compare-clear",',
'    if report.is_some() || stale {\n        actions.push(item("pdf-compare-clear",');
replace(panel, '    match &report {\n        None => sections.push(section("pdf-compare-entries",',
`    match report {
        None if stale => sections.push(section("pdf-compare-entries", title, vec![plain("pdf-compare-stale", label("The document changed. Run Compare again.", "Das Dokument wurde geändert. Vergleichen Sie erneut."))?])?),
        None => sections.push(section("pdf-compare-entries",`);
for (const [file, text] of files) fs.writeFileSync(file, text);
