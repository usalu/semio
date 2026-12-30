const fs=require("node:fs");
const path=require("node:path");
const [page]=process.argv.slice(2);
const files=new Map();
function replace(name,before,after) {
  const full=path.join(page,name);
  const old=files.get(full) ?? fs.readFileSync(full,"utf8");
  if(old.split(before).length!==2)throw Error("Source changed: "+name+" / "+before.slice(0,68));
  files.set(full,old.replace(before,after));
}
const author="✍️authoring/🦀️.rs";
replace(author, '    pub fn new(payload: &str) -> Self {\n        Self { payload: payload.to_string(), bytes: None, decoder: None }',
'    pub fn new(payload: String) -> Self {\n        Self { payload, bytes: None, decoder: None }');
replace(author, '    pub fn new(page: usize, payload: &str, selection: &str, replace: bool) -> Self {\n        Self { source: SourceJob::new(payload), selection: selection.to_string(), page, replace, plan: None }',
'    pub fn new(page: usize, payload: String, selection: String, replace: bool) -> Self {\n        Self { source: SourceJob::new(payload), selection, page, replace, plan: None }');
replace(author, `    let value: serde_json::Value = serde_json::from_str(payload).map_err(|error| fault(error.to_string()))?;
    let text = |key: &str| value.get(key).and_then(serde_json::Value::as_str).unwrap_or("").to_string();
    let number = |key: &str| value.get(key).and_then(serde_json::Value::as_f64).unwrap_or(0.0);
    let page = match value.get("page").and_then(serde_json::Value::as_u64) {
        Some(page) => resolve_page(slots, page)?,
        None => 0,
    };
    Ok(Fields { page, text: text("text"), extra: text("extra"), width: number("width"), height: number("height") })`,
`    let mut value: serde_json::Value = serde_json::from_str(payload).map_err(|error| fault(error.to_string()))?;
    let number = |key: &str| value.get(key).and_then(serde_json::Value::as_f64).unwrap_or(0.0);
    let page = match value.get("page").and_then(serde_json::Value::as_u64) {
        Some(page) => resolve_page(slots, page)?,
        None => 0,
    };
    let (width, height) = (number("width"), number("height"));
    let mut text = |key: &str| match value.get_mut(key) {
        Some(serde_json::Value::String(text)) => std::mem::take(text),
        _ => String::new(),
    };
    Ok(Fields { page, text: text("text"), extra: text("extra"), width, height })`);
replace(author, `            let Fields { page, text, extra, width, height } = fields(payload, snapshot.pages.len() + usize::from(self.tool != "replace-page"))?;
            if self.job.is_none() {`,
`            if self.job.is_none() {
                let Fields { page, text, extra, width, height } = fields(payload, snapshot.pages.len() + usize::from(self.tool != "replace-page"))?;`);
replace(author, 'other => Job::Import(ImportJob::new(page, &text, &extra, other == "replace-page")),',
'other => Job::Import(ImportJob::new(page, text, extra, other == "replace-page")),');
const compare="🆚️compare/🦀️.rs";
replace(compare, "    pub fn new(payload: &str) -> Self {", "    pub fn new(payload: String) -> Self {");
replace(compare, `            let value: Value = serde_json::from_str(payload).map_err(|error| Fault::from(error.to_string().as_str()))?;
            self.job = Some(CompareJob::new(value["text"].as_str().unwrap_or_default()));`,
`            let mut value: Value = serde_json::from_str(payload).map_err(|error| Fault::from(error.to_string().as_str()))?;
            let text = match value.get_mut("text") {
                Some(Value::String(text)) => std::mem::take(text),
                _ => String::new(),
            };
            self.job = Some(CompareJob::new(text));`);
for (const [file, text] of files) fs.writeFileSync(file, text);
