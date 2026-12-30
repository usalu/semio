/** 🧪 Validate the shared literal parser against the exact model before mounting. */
import assert from "node:assert/strict";import {spawnSync} from "node:child_process";import {readFileSync,mkdirSync} from "node:fs";import {join,dirname,resolve} from "node:path";import {fileURLToPath} from "node:url";import {createHash} from "node:crypto";
const here=dirname(fileURLToPath(import.meta.url)),root=resolve(here,"../../../../../../..");const wb=join(root,"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/📘️workbook");const path=join(wb,"validation.rs");const live=readFileSync(path,"utf8");console.log("input",createHash("sha256").update(live).digest("hex"));function once(s:string,a:string,b:string){assert.equal(s.split(a).length,2,"anchor changed");return s.replace(a,()=>b)}
const anchor=`fn list_atom(value: &str) -> bool {
    !value.is_empty() && value.len() <= 32
        && value.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
}`;
const addition=`

/// 📋 A fixed-size list of plain literal choices, in authored order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ValidationListOptions { bytes: [u8; 253], len: u8, count: u8 }
impl ValidationListOptions {
    /// 🔢 Reports the number of admitted choices.
    pub fn len(&self) -> usize { usize::from(self.count) }
    /// 🔍 Borrows one choice without allocation.
    pub fn get(&self, index: usize) -> Option<&str> {
        std::str::from_utf8(&self.bytes[..usize::from(self.len)]).ok()?.split(',').nth(index)
    }
}

pub(super) fn literal_list_options(formula: &str) -> Option<ValidationListOptions> {
    if formula.len() > 255 { return None; }
    let inner = formula.strip_prefix('"')?.strip_suffix('"')?;
    let mut count = 0usize;
    for value in inner.split(',') { count += 1; if count > 32 || !list_atom(value) { return None; } }
    let mut bytes = [0; 253];
    bytes[..inner.len()].copy_from_slice(inner.as_bytes());
    Some(ValidationListOptions { bytes, len: inner.len() as u8, count: count as u8 })
}`;
let candidate=once(live,anchor,anchor+addition);
const before=`    if rule.lower.len() > 255 { return Indeterminate; }
    let Some(inner) = rule.lower.strip_prefix('"').and_then(|value| value.strip_suffix('"')) else { return Indeterminate; };
    let mut count = 0usize;
    for item in inner.split(',') {
        count += 1;
        if count > 32 || !list_atom(item) { return Indeterminate; }
    }`;
candidate=once(candidate,before,'    let Some(options) = literal_list_options(rule.lower) else { return Indeterminate; };');candidate=once(candidate,"    for item in inner.split(',') {\n        if item == text.as_str()", "    for index in 0..options.len() {\n        let Some(item) = options.get(index) else { return Indeterminate; };\n        if item == text.as_str()");
const harness='mod validation {\n'+candidate+'\n}\nfn main(){let a=std::env::args().nth(1).unwrap();match validation::literal_list_options(&a){Some(v)=>println!("{}",(0..v.len()).map(|i|v.get(i).unwrap()).collect::<Vec<_>>().join("|")),None=>println!("-")}}';
const out=join(here,"🗑️generated","options-parser");mkdirSync(out,{recursive:true});const rustc=join(process.env.CARGO_HOME??join(process.env.HOME??process.env.USERPROFILE??"",".cargo"),"bin",process.platform==="win32"?"rustc.exe":"rustc");const exe=join(out,process.platform==="win32"?"parser.exe":"parser");const result=spawnSync(rustc,["+nightly-2026-07-20","--edition=2024","-","-o",exe],{input:harness,encoding:"utf8",timeout:120000});assert.equal(result.status,0,result.stderr||String(result.error));const fixture=JSON.parse(readFileSync(join(here,"validation-options-cases.json"),"utf8"));for(const c of fixture.cases){const r=spawnSync(exe,[c.formula],{encoding:"utf8",timeout:10000});assert.equal(r.status,0,r.stderr);assert.equal(r.stdout.trim(),c.options===null?"-":c.options.join("|"),c.id)}console.log(fixture.cases.length+" candidate parser cases pass with exact model in memory.");


const test=String.raw`
#[test]
fn neutral_literal_option_grammar() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("validation-options-cases.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let actual = literal_list_options(case["formula"].as_str().unwrap());
        match case["options"].as_array() {
            None => assert!(actual.is_none(), "{}", case["id"]),
            Some(expected) => {
                let choices = actual.expect("expected options");
                assert_eq!(choices.len(), expected.len(), "{}", case["id"]);
                for (index, item) in expected.iter().enumerate() { assert_eq!(choices.get(index), item.as_str(), "{}", case["id"]); }
                assert_eq!(choices.get(expected.len()), None);
            }
        }
    }
}
`;
const tests=join(wb,"validation-test.rs"),oldTests=readFileSync(tests,"utf8");assert(!oldTests.includes("fn neutral_literal_option_grammar"));
const updates=new Map([[join(wb,"validation-options-cases.schema.json"),readFileSync(join(here,"validation-options-cases.schema.json"),"utf8")],[join(wb,"validation-options-cases.json"),readFileSync(join(here,"validation-options-cases.json"),"utf8")],[tests,oldTests+test],[path,candidate]]);
for(const [p,s] of updates)await Bun.write(p,s);for(const [p,s] of updates){assert.equal(readFileSync(p,"utf8"),s);console.log(createHash("sha256").update(s).digest("hex"),p)}
