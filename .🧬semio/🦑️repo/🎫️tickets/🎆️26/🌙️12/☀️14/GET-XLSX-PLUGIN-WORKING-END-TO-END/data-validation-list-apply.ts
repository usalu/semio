/** 🧪 Test the proposed source transformation in memory before a coordinated product batch. */
import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {readFileSync,mkdirSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {fileURLToPath} from "node:url";

const here=dirname(fileURLToPath(import.meta.url));
const root=resolve(here,"../../../../../../..");
const base=join(root,"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base");
const wb=join(base,"🧬️schema/💡️inferences/📘️workbook");
const paths={model:join(wb,"validation.rs"),aggregation:join(wb,"validation-cursor.rs"),xml:join(wb,"validation-xml-cursor.rs"),editor:join(base,"✏️editor/🦀️.rs"),work:join(base,"✏️editor/validation-entry-work.rs"),rules:join(base,"✏️editor/🧭️edit-rules/🦀️.rs")};
const live=Object.fromEntries(Object.entries(paths).map(([name,path])=>[name,readFileSync(path,"utf8")]));
for(const [name,text] of Object.entries(live))console.log(`${name} ${createHash("sha256").update(text).digest("hex")}`);
function once(text:string, old:string, next:string):string { assert.equal(text.split(old).length,2,`non-unique anchor ${old.slice(0,90)}`);return text.replace(old,()=>next); }

const oldDraft=`#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ValidationDraft { Blank, Number(f64), Unsupported }`;
const newDraft=`#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ValidationText { bytes: [u8; 32], len: u8 }

impl ValidationText {
    /// 🔤 Borrows the ASCII bytes admitted by the draft constructor.
    pub fn as_str(&self) -> &str { std::str::from_utf8(&self.bytes[..usize::from(self.len)]).expect("validated ASCII") }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ValidationDraft { Blank, Number(f64), Text(ValidationText), Unsupported }

impl ValidationDraft {
    /// ✏️ Captures one bounded plain ASCII list atom or records unsupported text.
    pub fn text(value: &str) -> Self {
        if !list_atom(value) { return Self::Unsupported; }
        let mut bytes = [0; 32];
        bytes[..value.len()].copy_from_slice(value.as_bytes());
        Self::Text(ValidationText { bytes, len: value.len() as u8 })
    }
}`;
let model=once(live.model,oldDraft,newDraft);
const begin=model.indexOf("/// 🧮 Classifies bounded whole-number literal rules");
const start=model.indexOf("    if rule.kind != \"whole\"",begin);
const end=model.indexOf("\n}\n\n#[cfg(test)]",start);
assert(begin>=0&&start>begin&&end>start,"scalar classifier anchors changed");
const whole=model.slice(start,end);
const prefix=`fn list_atom(value: &str) -> bool {
    !value.is_empty() && value.len() <= 32
        && value.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
}

pub(super) fn validation_target_applies(ranges: &[&str], target: &str) -> Option<bool> {
    if target.len() > 32 || ranges.is_empty() || ranges.len() > 256 { return None; }
    let (row, column) = coordinate(target)?;
    let mut applies = false;
    let mut bytes = 0usize;
    for range in ranges {
        bytes = bytes.checked_add(range.len())?;
        if bytes > 8192 { return None; }
        let (first, last) = range.split_once(':').unwrap_or((range, range));
        let ((r1, c1), (r2, c2)) = (coordinate(first)?, coordinate(last)?);
        if r1 > r2 || c1 > c2 { return None; }
        applies |= (r1..=r2).contains(&row) && (c1..=c2).contains(&column);
    }
    Some(applies)
}

fn classify_literal_list(rule: &LiteralValidationRule<'_>, draft: ValidationDraft) -> ValidationOutcome {
    use ValidationOutcome::*;
    if rule.lower.is_empty() || !rule.upper.is_empty() { return Indeterminate; }
    if rule.show_error != Some(true) { return NoAlert; }
    if rule.lower.len() > 255 { return Indeterminate; }
    let Some(inner) = rule.lower.strip_prefix('"').and_then(|value| value.strip_suffix('"')) else { return Indeterminate; };
    let mut count = 0usize;
    for item in inner.split(',') {
        count += 1;
        if count > 32 || !list_atom(item) { return Indeterminate; }
    }
    let text = match draft {
        ValidationDraft::Blank if rule.allow_blank => return Accept,
        ValidationDraft::Blank => return Indeterminate,
        ValidationDraft::Text(value) => value,
        _ => return Indeterminate,
    };
    let mut case_only = false;
    for item in inner.split(',') {
        if item == text.as_str() { return Accept; }
        case_only |= item.eq_ignore_ascii_case(text.as_str());
    }
    if case_only { return Indeterminate; }
    match rule.error_style { None | Some("stop") => Reject, Some("warning") => Warning, _ => Indeterminate }
}

pub(super) fn classify_applicable_validation(rule: &LiteralValidationRule<'_>, draft: ValidationDraft) -> ValidationOutcome {
    use ValidationOutcome::*;
    if rule.kind == "list" { return classify_literal_list(rule, draft); }
`;
const suffix=`
/// 🧮 Classifies a bounded literal rule after checking its target.
pub fn classify_literal_validation(rule: &LiteralValidationRule<'_>, target: &str, draft: ValidationDraft) -> ValidationOutcome {
    match validation_target_applies(rule.ranges, target) {
        Some(true) => classify_applicable_validation(rule, draft),
        Some(false) => ValidationOutcome::NotApplicable,
        None => ValidationOutcome::Indeterminate,
    }
}
`;
model=model.slice(0,begin)+prefix+whole+"\n}\n"+suffix+model.slice(end+2);
let xml=once(live.xml,
    'let value = match values { [XmlNode::Text { text }] | [XmlNode::CData { text }] if text.len() <= 20 => text.as_str(), _ => return Err(()) };',
    'let value = match values { [XmlNode::Text { text }] | [XmlNode::CData { text }] => text.as_str(), _ => return Err(()) };');
xml=once(xml,"    Ok(classify_literal_validation(&projected, target, draft))",
`    match super::validation::validation_target_applies(&ranges[..count], target) {
        Some(false) => return Ok(ValidationOutcome::NotApplicable),
        None => return Err(()),
        Some(true) => {}
    }
    if projected.kind == "list" && (lower.is_none_or(str::is_empty) || upper.is_some()) { return Ok(ValidationOutcome::Indeterminate); }
    Ok(super::validation::classify_applicable_validation(&projected, draft))`);
const draft=once(live.work,
    '        XlsxCellValue::Number(number) => ValidationDraft::Number(number),\n        _ => ValidationDraft::Unsupported,',
    '        XlsxCellValue::Number(number) => ValidationDraft::Number(number),\n        XlsxCellValue::InlineString(text) => ValidationDraft::text(&text),\n        _ => ValidationDraft::Unsupported,');
const sync=`//! 🔎 Bounded synchronous wrapper around the worksheet validation cursor.
use super::{ValidationDraft, ValidationOutcome, ValidationScanSource, ValidationScanStep, ValidationWorksheetCursor, XmlNode};

/// 🧮 Projects bounded worksheet rules without granting publication authority.
pub fn classify_worksheet_validation(root: &XmlNode, target: &str, draft: ValidationDraft) -> ValidationOutcome {
    let source = ValidationScanSource { snapshot: root as *const XmlNode as usize, generation: 0, revision: [0; 32] };
    let Some(mut cursor) = ValidationWorksheetCursor::new(root, target, draft, source) else { return ValidationOutcome::Indeterminate; };
    for _ in 0..514 {
        match cursor.advance(root, source, true) {
            ValidationScanStep::Progress | ValidationScanStep::Pending => {},
            ValidationScanStep::Complete(outcome) => return outcome,
            ValidationScanStep::Cancelled | ValidationScanStep::Stale => return ValidationOutcome::Indeterminate,
        }
    }
    ValidationOutcome::Indeterminate
}

#[cfg(test)]
#[path = "validation-worksheet-test.rs"]
mod tests;
`;
const fixture=JSON.parse(readFileSync(join(here,"data-validation-list-scope-cases.json"),"utf8"));
const wholeFixture=JSON.parse(readFileSync(join(wb,"validation-cases.json"),"utf8"));
const drafts=JSON.parse(readFileSync(join(here,"data-validation-list-draft-cases.json"),"utf8"));
const out=join(here,"🗑️generated","list-candidate-check");mkdirSync(out,{recursive:true});
const cargoHome=process.env.CARGO_HOME??join(process.env.HOME??process.env.USERPROFILE??"",".cargo");
const rustc=join(cargoHome,"bin",process.platform==="win32"?"rustc.exe":"rustc");
function build(source:string,name:string):string {
 const exe=join(out,process.platform==="win32"?name+".exe":name);
 const p=spawnSync(rustc,["+nightly-2026-07-20","--edition=2024","-","-o",exe],{input:source,encoding:"utf8",timeout:120_000});
 assert.equal(p.status,0,p.stderr||String(p.error)); return exe;
}
function run(exe:string,args:string[]):string {
 const p=spawnSync(exe,args,{encoding:"utf8",timeout:10_000});assert.equal(p.status,0,p.stderr);return p.stdout.trim();
}
function inlineModule(text:string, token:string, name:string, code:string):string {
 return once(text,`#[path = ${token}]\nmod ${name};`,`mod ${name} {\n${code}\n}`);
}
let cursorHarness=readFileSync(join(here,"data-validation-list-live-cursor-template.rs"),"utf8");
cursorHarness=inlineModule(cursorHarness,"__VALIDATION__","validation",model);
cursorHarness=inlineModule(cursorHarness,"__AGGREGATION__","aggregation",live.aggregation);
cursorHarness=inlineModule(cursorHarness,"__XML_CURSOR__","xml_cursor",xml);
cursorHarness=once(cursorHarness,"pub use xml_cursor::ValidationWorksheetCursor;","pub use xml_cursor::ValidationWorksheetCursor;\nmod worksheet {\n"+sync+"\n}");
cursorHarness=once(cursorHarness,'let mut attrs = vec![("type",item[5].as_str()),("sqref",item[0].as_str()),("allowBlank",if item[4] == "true" {"1"} else {"0"}),("errorStyle",item[3].as_str())];',
'let mut attrs = vec![("type",item[5].as_str()),("sqref",item[0].as_str()),("allowBlank",if item[4] == "true" {"1"} else {"0"})]; if item[3] != "null" { attrs.push(("errorStyle",item[3].as_str())); }');
cursorHarness=once(cursorHarness,'_ => ValidationDraft::Unsupported };','"text" => ValidationDraft::text(&args[2]), _ => ValidationDraft::Unsupported };');
cursorHarness=once(cursorHarness,'    let changed = ValidationScanSource { generation: source.generation + 1, ..source };',
'    assert_eq!(worksheet::classify_worksheet_validation(&root,&args[0],draft),outcome);\n    let changed = ValidationScanSource { generation: source.generation + 1, ..source };');
const cursorExe=build(cursorHarness,"cursor");
for(const item of fixture.cases){
 const rules=item.rules.flatMap((rule:any)=>[rule.scope,rule.formula,String(rule.show),rule.style,String(rule.allow),rule.type,String(rule.markup),String(rule.formula2)]);
 const output=run(cursorExe,[item.target,item.draft.kind,item.draft.value===null?"":String(item.draft.value),String(item.rules.length),...rules]);
 assert.equal(output.split("|")[0],item.expected,item.id);
}
for(const item of wholeFixture.cases){
 const baseRule=wholeFixture.rule;
 const show=Object.hasOwn(item,"showErrorMessage")?item.showErrorMessage:baseRule.showErrorMessage;
 const style=Object.hasOwn(item,"errorStyle")?item.errorStyle:baseRule.errorStyle;
 const allow=Object.hasOwn(item,"allowBlank")?item.allowBlank:baseRule.allowBlank;
 const kind=item.draft===null?"blank":"number";
 const rules=[baseRule.ranges.join(" "),baseRule.formula1,String(show),String(style),String(allow),"whole","true",baseRule.formula2];
 const output=run(cursorExe,[item.target,kind,item.draft===null?"":String(item.draft),"1",...rules]);
 assert.equal(output.split("|")[0],item.expected,item.id);
}
function functionText(text:string, marker:string):string { const start=text.indexOf(marker);assert(start>=0&&text.indexOf(marker,start+1)<0,marker);const end=text.indexOf("\n}\n",start);assert(end>=0,marker);return text.slice(start,end+2); }
const constants=["VALIDATION_REJECTED","VALIDATION_UNAVAILABLE"].map(name=>{const x=live.rules.split("\n").filter(line=>line.startsWith(`pub(super) const ${name}:`));assert.equal(x.length,1);return x[0];}).join("\n");
let draftHarness=readFileSync(join(here,"data-validation-list-live-draft-template.rs"),"utf8");
draftHarness=inlineModule(draftHarness,"__VALIDATION_PATH__","validation",model);
const replacements={__DECIMAL__:functionText(live.editor,"pub(crate) fn xlsx_decimal_separator("),__NUMBER__:functionText(live.editor,"pub(crate) fn parse_xlsx_number("),__PARSE__:functionText(live.editor,"pub fn parse_xlsx_cell_value("),__BOOLEAN__:functionText(live.editor,"fn parse_xlsx_boolean("),__ARRAY_FAULT__:functionText(live.editor,"fn xlsx_array_fault("),__CONSTS__:constants,__DRAFT__:functionText(draft,"fn draft("),__REFUSAL__:functionText(draft,"fn no_rule_result(")};
for(const [token,value] of Object.entries(replacements)){assert(draftHarness.includes(token),token);draftHarness=draftHarness.replace(token,value);}
draftHarness=once(draftHarness,'            ValidationDraft::Unsupported => "unsupported".into(),','            ValidationDraft::Text(value) => format!("text:{}", value.as_str()),\n            ValidationDraft::Unsupported => "unsupported".into(),');
const draftExe=build(draftHarness,"draft");
for(const item of drafts.drafts)assert.equal(run(draftExe,["--draft",item.input]),item.candidate,item.id);
for(const item of drafts.refusals)assert.equal(run(draftExe,["--refusal",item.outcome]),item.code,item.outcome);
console.log(`${fixture.cases.length} list scope cases, ${wholeFixture.cases.length} whole-rule regressions, ${drafts.drafts.length} draft cases and ${drafts.refusals.length} refusal mappings pass for the in-memory candidate.`);
console.log("Actual scalar and XML source are transformed only in memory; XML data, formula parsing and Fault storage are simulated. No product file was written.");


const scopeTest = String.raw`
#[test]
fn neutral_list_rules_respect_scope_and_markup() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("validation-list-scope-cases.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let rules = case["rules"].as_array().unwrap().iter().map(|rule| {
            let mut attrs = vec![("type", rule["type"].as_str().unwrap()), ("sqref", rule["scope"].as_str().unwrap()), ("allowBlank", if rule["allow"].as_bool().unwrap() { "1" } else { "0" })];
            if let Some(flag) = rule["show"].as_bool() { attrs.push(("showErrorMessage", if flag { "1" } else { "0" })); }
            if let Some(style) = rule["style"].as_str() { attrs.push(("errorStyle", style)); }
            let mut children = vec![node("formula1", &[], vec![text(rule["formula"].as_str().unwrap())])];
            if let Some(value) = rule["formula2"].as_str() { children.push(node("formula2", &[], vec![text(value)])); }
            if !rule["markup"].as_bool().unwrap() { children.push(node("unknown", &[], vec![])); }
            node("dataValidation", &attrs, children)
        }).collect();
        let root = node("worksheet", &[("xmlns", SML)], vec![node("dataValidations", &[], rules)]);
        let draft = match case["draft"]["kind"].as_str().unwrap() {
            "text" => ValidationDraft::text(case["draft"]["value"].as_str().unwrap()),
            "blank" => ValidationDraft::Blank,
            "number" => ValidationDraft::Number(case["draft"]["value"].as_f64().unwrap()),
            _ => ValidationDraft::Unsupported,
        };
        let expected = match case["expected"].as_str().unwrap() {
            "accept" => ValidationOutcome::Accept, "reject" => ValidationOutcome::Reject,
            "warning" => ValidationOutcome::Warning, "no-alert" => ValidationOutcome::NoAlert,
            "not-applicable" => ValidationOutcome::NotApplicable, "indeterminate" => ValidationOutcome::Indeterminate,
            _ => panic!("unknown outcome"),
        };
        let target = case["target"].as_str().unwrap();
        assert_eq!(run(&root, target, draft), ValidationScanStep::Complete(expected), "{}", case["id"]);
        assert_eq!(super::super::classify_worksheet_validation(&root, target, draft), expected, "{}", case["id"]);
    }
}
`;
const draftTest = String.raw`
    #[test]
    fn literal_list_drafts_follow_native_scalar_parser() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("\u{1f9ea}\uFE0Ftests/\u{1f9eb}\uFE0Ffixtures/validation-list-draft.json")).unwrap();
        for case in fixture["drafts"].as_array().unwrap() {
            let actual = match draft(case["input"].as_str().unwrap()) {
                ValidationDraft::Blank => "blank".to_owned(),
                ValidationDraft::Number(number) => format!("number:{number}"),
                ValidationDraft::Text(value) => format!("text:{}", value.as_str()),
                ValidationDraft::Unsupported => "unsupported".to_owned(),
            };
            assert_eq!(actual, case["candidate"].as_str().unwrap(), "{}", case["id"]);
        }
    }
`;
const mount=join(wb,"validation-xml-cursor-test.rs");
const mountText=readFileSync(mount,"utf8");
assert(!mountText.includes("fn neutral_list_rules_respect_scope_and_markup"));
const rootPath=join(wb,"\u{1f980}\uFE0F.rs");
const rootText=once(readFileSync(rootPath,"utf8"),"pub use validation::{classify_literal_validation, LiteralValidationRule, ValidationDraft, ValidationOutcome};","pub use validation::{classify_literal_validation, LiteralValidationRule, ValidationDraft, ValidationOutcome, ValidationText};");
const workText=once(draft,"\n#[cfg(test)]\nmod tests {","\n#[cfg(test)]\nmod tests {");
assert(workText.endsWith("}\n"));
const updates = new Map([
 [paths.model,model], [paths.xml,xml.replace("ValidationScanStep, classify_literal_validation, LiteralValidationRule", "ValidationScanStep, LiteralValidationRule")],
 [join(wb,"validation-worksheet.rs"),sync], [paths.work,workText.slice(0,-2)+draftTest+"}\n"],
 [rootPath,rootText], [mount,mountText+scopeTest],
 [join(wb,"validation-list-scope-cases.json"),readFileSync(join(here,"data-validation-list-scope-cases.json"),"utf8")],
 [join(wb,"validation-list-scope-cases.schema.json"),readFileSync(join(here,"data-validation-list-scope-cases.schema.json"),"utf8")],
 [join(base,"\u270F\uFE0Feditor/\u{1f9ea}\uFE0Ftests/\u{1f9eb}\uFE0Ffixtures/validation-list-draft.json"),readFileSync(join(here,"data-validation-list-draft-cases.json"),"utf8")],
 [join(base,"\u270F\uFE0Feditor/\u{1f9ea}\uFE0Ftests/\u{1f9eb}\uFE0Ffixtures/validation-list-draft.schema.json"),readFileSync(join(here,"data-validation-list-draft-cases.schema.json"),"utf8")],
]);
for(const [path,value] of updates) await Bun.write(path,value);
for(const [path,value] of updates) { assert.equal(readFileSync(path,"utf8"),value); console.log(createHash("sha256").update(value).digest("hex"),path); }
