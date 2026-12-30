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
replace(report, "    revision: [u8; 32],\n}", "    revision: [u8; 32],\n    action_token: String,\n}");
replace(report, '"revision": source.revision }', '"revision": source.revision, "actionToken": source.action_token }');
replace(report, "            Some(CompareReportSource { instance, document, revision })",
`            let action_token = source.get("actionToken")?.as_str()?;
            if action_token.len() != 33 || !action_token.bytes().enumerate().all(|(index, byte)| {
                if index == 16 { byte == b':' } else { byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte) }
            }) { return None; }
            Some(CompareReportSource { instance, document, revision, action_token: action_token.to_owned() })`);
replace(report, "        self.source = Some(CompareReportSource { instance: operation.app_instance_id, document: operation.parent_document_id.clone(), revision: operation.canonical_base_revision });",
`        self.source = Some(CompareReportSource {
            instance: operation.app_instance_id,
            document: operation.parent_document_id.clone(),
            revision: operation.canonical_base_revision,
            action_token: format!("{:016x}:{:016x}", operation.generation, operation.operation_id),
        });`);
replace(report, "    /// 📍️ The current page a change shows on;", `    /// 🎟️ The report identity carried by its rendered rows.
    pub fn action_token(&self) -> Option<&str> {
        self.source.as_ref().map(|source| source.action_token.as_str())
    }

    /// 📍️ The current page a change shows on;`);
const panel = "🖼️page/🗂️panels/🦀️.rs";
replace(panel, '"go-to-change", arguments(&[("text", &index.to_string())], &[])?)',
'"go-to-change", arguments(&[("text", &index.to_string()), ("extra", report.action_token().unwrap_or_default())], &[])?)');
const actions = "🖼️page/🔭️view/🎬️actions/🦀️.rs";
replace(actions, '"go-to-change" => vec![ActionArgDef::text("text", LocalizedLabel::native("Difference", "Unterschied")).min_length(1).required()],',
`"go-to-change" => vec![
                ActionArgDef::text("text", LocalizedLabel::native("Difference", "Unterschied")).min_length(1).required(),
                ActionArgDef::text("extra", LocalizedLabel::native("Comparison report", "Vergleichsbericht")).min_length(33).required(),
            ],`);
const work = "🫧️transient/🧵️work/🦀️.rs";
replace(work, "ViewIntent::GoToChange(_) if current_comparison(&current.comparison, index_source).is_none() => return forwarded(Vec::new()),",
`ViewIntent::GoToChange(_) => {
                    let report = current_comparison(&current.comparison, index_source);
                    if !report.is_some_and(|report| report.action_token() == value["extra"].as_str()) {
                        return forwarded(Vec::new());
                    }
                }`);
for (const [file, text] of files) fs.writeFileSync(file, text);
