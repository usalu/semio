/** 🧪 Test the bounded comparison candidate against exact live sources before publication. */
import assert from "node:assert/strict";import {spawnSync} from "node:child_process";import {readFileSync,mkdirSync} from "node:fs";import {join,dirname,resolve} from "node:path";import {fileURLToPath} from "node:url";import {createHash} from "node:crypto";
const here=dirname(fileURLToPath(import.meta.url)),root=resolve(here,"../../../../../../..");const wb=join(root,"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/📘️workbook");
const paths={model:join(wb,"validation.rs"),xml:join(wb,"validation-xml-cursor.rs"),agg:join(wb,"validation-cursor.rs")};const live=Object.fromEntries(Object.entries(paths).map(([k,p])=>[k,readFileSync(p,"utf8")]));for(const [k,s] of Object.entries(live))console.log(k,createHash("sha256").update(s).digest("hex"));
function once(s:string,a:string,b:string){assert.equal(s.split(a).length,2,"anchor changed");return s.replace(a,()=>b)}
const old=`    if rule.kind != "whole" || rule.operator != "between" || rule.lower.len() > 20 || rule.upper.len() > 20 { return Indeterminate; }
    let (Ok(lower), Ok(upper)) = (rule.lower.parse::<i64>(), rule.upper.parse::<i64>()) else { return Indeterminate; };
    const EXACT: i64 = 9_007_199_254_740_991;
    if lower > upper || lower < -EXACT || upper > EXACT { return Indeterminate; }
    let valid = match draft {
        ValidationDraft::Blank if rule.allow_blank => true,
        ValidationDraft::Blank => false,
        ValidationDraft::Number(value) if value.is_finite() => value.fract() == 0.0 && value >= lower as f64 && value <= upper as f64,
        _ => return Indeterminate,
    };`;
const replacement=`    if rule.kind != "whole" || rule.lower.len() > 20 || rule.upper.len() > 20 { return Indeterminate; }
    let paired = matches!(rule.operator, "between" | "notBetween");
    if !paired && (!matches!(rule.operator, "equal" | "notEqual" | "lessThan" | "lessThanOrEqual" | "greaterThan" | "greaterThanOrEqual") || !rule.upper.is_empty()) { return Indeterminate; }
    let Ok(lower) = rule.lower.parse::<i64>() else { return Indeterminate; };
    const EXACT: i64 = 9_007_199_254_740_991;
    if !(-EXACT..=EXACT).contains(&lower) { return Indeterminate; }
    let upper = if paired {
        let Ok(value) = rule.upper.parse::<i64>() else { return Indeterminate; };
        if !(-EXACT..=EXACT).contains(&value) || lower > value { return Indeterminate; }
        value
    } else { lower };
    let valid = match draft {
        ValidationDraft::Blank if rule.allow_blank => true,
        ValidationDraft::Blank => false,
        ValidationDraft::Number(value) if value.is_finite() => value.fract() == 0.0 && match rule.operator {
            "between" => value >= lower as f64 && value <= upper as f64,
            "notBetween" => value < lower as f64 || value > upper as f64,
            "equal" => value == lower as f64,
            "notEqual" => value != lower as f64,
            "lessThan" => value < lower as f64,
            "lessThanOrEqual" => value <= lower as f64,
            "greaterThan" => value > lower as f64,
            "greaterThanOrEqual" => value >= lower as f64,
            _ => false,
        },
        _ => return Indeterminate,
    };`;
const model=once(live.model,old,replacement);
const anchor='    if projected.kind == "list" && (lower.is_none_or(str::is_empty) || upper.is_some()) { return Ok(ValidationOutcome::Indeterminate); }';
const xml=once(live.xml,anchor,anchor+'\n    if projected.kind == "whole" && !matches!(projected.operator, "between" | "notBetween") && upper.is_some() { return Ok(ValidationOutcome::Indeterminate); }');
let harness=readFileSync(join(here,"data-validation-list-live-cursor-template.rs"),"utf8");for(const [token,name,body] of [["__VALIDATION__","validation",model],["__AGGREGATION__","aggregation",live.agg],["__XML_CURSOR__","xml_cursor",xml]])harness=once(harness,'#[path = '+token+']\nmod '+name+';','mod '+name+' {\n'+body+'\n}');
harness=once(harness,'assert_eq!(args.len(), 4 + count * 8);','assert_eq!(args.len(), 5 + count * 8);');harness=once(harness,'for item in args[4..].chunks_exact(8) {','for item in args[5..].chunks_exact(8) {');harness=once(harness,'("errorStyle",item[3].as_str())];','("operator",args[4].as_str())]; if item[3] != "null" { attrs.push(("errorStyle",item[3].as_str())); }');
const out=join(here,"🗑️generated","comparison-candidate");mkdirSync(out,{recursive:true});const rustc=join(process.env.CARGO_HOME??join(process.env.HOME??process.env.USERPROFILE??"",".cargo"),"bin",process.platform==="win32"?"rustc.exe":"rustc");const exe=join(out,process.platform==="win32"?"cursor.exe":"cursor");const built=spawnSync(rustc,["+nightly-2026-07-20","--edition=2024","-","-o",exe],{input:harness,encoding:"utf8",timeout:120000});assert.equal(built.status,0,built.stderr||String(built.error));
const fixture=JSON.parse(readFileSync(join(here,"data-validation-comparison-cases.json"),"utf8"));for(const c of fixture.cases){const kind=c.draft===null?"blank":typeof c.draft==="number"?"number":"unsupported";const args=["A1",kind,c.draft===null?"":String(c.draft),"1",c.operator,"A1",c.formula1,String(c.show),String(c.style),String(c.allowBlank),"whole","true",String(c.formula2)];const result=spawnSync(exe,args,{encoding:"utf8",timeout:10000});assert.equal(result.status,0,c.id+": "+result.stderr);assert.equal(result.stdout.trim().split("|")[0],c.expected,c.id)}
console.log(fixture.cases.length+" candidate comparisons passed against live cursor with simulated XML ports; no product file changed.");


const test=String.raw`
#[test]
fn neutral_whole_comparisons_keep_formula_shape() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("validation-comparison-cases.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut attrs = vec![("type", "whole"), ("operator", case["operator"].as_str().unwrap()), ("sqref", "A1"), ("allowBlank", if case["allowBlank"].as_bool().unwrap() { "1" } else { "0" })];
        if let Some(flag) = case["show"].as_bool() { attrs.push(("showErrorMessage", if flag { "1" } else { "0" })); }
        if let Some(style) = case["style"].as_str() { attrs.push(("errorStyle", style)); }
        let mut children = vec![node("formula1", &[], vec![text(case["formula1"].as_str().unwrap())])];
        if let Some(value) = case["formula2"].as_str() { children.push(node("formula2", &[], vec![text(value)])); }
        let root = node("worksheet", &[("xmlns", SML)], vec![node("dataValidations", &[], vec![node("dataValidation", &attrs, children)])]);
        let draft = match &case["draft"] { serde_json::Value::Null => ValidationDraft::Blank, value if value.is_number() => ValidationDraft::Number(value.as_f64().unwrap()), _ => ValidationDraft::Unsupported };
        let expected = match case["expected"].as_str().unwrap() {
            "accept" => ValidationOutcome::Accept, "reject" => ValidationOutcome::Reject,
            "warning" => ValidationOutcome::Warning, "no-alert" => ValidationOutcome::NoAlert,
            "indeterminate" => ValidationOutcome::Indeterminate, _ => panic!("unknown outcome"),
        };
        assert_eq!(run(&root, "A1", draft), ValidationScanStep::Complete(expected), "{}", case["id"]);
        assert_eq!(super::super::classify_worksheet_validation(&root, "A1", draft), expected, "{}", case["id"]);
    }
}
`;
const target=join(wb,"validation-xml-cursor-test.rs");const current=readFileSync(target,"utf8");assert(!current.includes("fn neutral_whole_comparisons_keep_formula_shape"));
const updates=new Map([[join(wb,"validation-comparison-cases.schema.json"),readFileSync(join(here,"data-validation-comparison-cases.schema.json"),"utf8")],[join(wb,"validation-comparison-cases.json"),readFileSync(join(here,"data-validation-comparison-cases.json"),"utf8")],[target,current+test],[paths.model,model],[paths.xml,xml]]);
for(const [path,value] of updates)await Bun.write(path,value);for(const [path,value] of updates){assert.equal(readFileSync(path,"utf8"),value);console.log(createHash("sha256").update(value).digest("hex"),path)}
