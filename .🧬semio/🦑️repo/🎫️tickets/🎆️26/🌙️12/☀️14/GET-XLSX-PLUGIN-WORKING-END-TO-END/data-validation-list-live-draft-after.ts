/** 🧪 Exercises exact live parser/draft/refusal functions through explicitly simulated ports. */
import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {readFileSync,mkdirSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
const here=dirname(fileURLToPath(import.meta.url));
const root=resolve(here,"../../../../../../..");
const base=join(root,"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base");
const paths={editor:join(base,"✏️editor/🦀️.rs"),work:join(base,"✏️editor/validation-entry-work.rs"),rules:join(base,"✏️editor/🧭️edit-rules/🦀️.rs"),validation:join(base,"🧬️schema/💡️inferences/📘️workbook/validation.rs")};
const live=Object.fromEntries(Object.entries(paths).map(([name,path])=>[name,readFileSync(path,"utf8")]));
for(const [name,text] of Object.entries(live))console.log(`${name} ${createHash("sha256").update(text).digest("hex")}`);
function functionText(text:string, marker:string):string {
 const start=text.indexOf(marker); assert(start>=0&&text.indexOf(marker,start+1)<0,`missing/duplicate ${marker}`);
 const end=text.indexOf("\n}\n",start); assert(end>=0,`missing end ${marker}`); return text.slice(start,end+2);
}
const constants=["VALIDATION_REJECTED","VALIDATION_UNAVAILABLE"].map(name=>{
 const matches=live.rules.split("\n").filter(line=>line.startsWith(`pub(super) const ${name}:`)); assert.equal(matches.length,1); return matches[0];
}).join("\n");
const replacements={
 __VALIDATION_PATH__:JSON.stringify(paths.validation),
 __DECIMAL__:functionText(live.editor,"pub(crate) fn xlsx_decimal_separator("),
 __NUMBER__:functionText(live.editor,"pub(crate) fn parse_xlsx_number("),
 __PARSE__:functionText(live.editor,"pub fn parse_xlsx_cell_value("),
 __BOOLEAN__:functionText(live.editor,"fn parse_xlsx_boolean("),
 __ARRAY_FAULT__:functionText(live.editor,"fn xlsx_array_fault("),
 __CONSTS__:constants,
 __DRAFT__:functionText(live.work,"fn draft("),
 __REFUSAL__:functionText(live.work,"fn no_rule_result("),
};
let source=readFileSync(join(here,"data-validation-list-live-draft-template.rs"),"utf8");
for(const [token,value] of Object.entries(replacements)){assert(source.includes(token),token);source=source.replace(token,value);}
source=source.replace('            ValidationDraft::Unsupported => "unsupported".into(),','            ValidationDraft::Text(value) => format!("text:{}", value.as_str()),\n            ValidationDraft::Unsupported => "unsupported".into(),');
const fixture=JSON.parse(readFileSync(join(here,"data-validation-list-draft-cases.json"),"utf8"));
const out=join(here,"🗑️generated","list-live-draft");mkdirSync(out,{recursive:true});
const cargoHome=process.env.CARGO_HOME??join(process.env.HOME??process.env.USERPROFILE??"",".cargo");
const rustc=join(cargoHome,"bin",process.platform==="win32"?"rustc.exe":"rustc");
const exe=join(out,process.platform==="win32"?"draft.exe":"draft");
const build=spawnSync(rustc,["+nightly-2026-07-20","--edition=2024","-","-o",exe],{input:source,encoding:"utf8",timeout:120_000});
assert.equal(build.status,0,build.stderr||String(build.error));
const run=(args:string[])=>{const p=spawnSync(exe,args,{encoding:"utf8",timeout:10_000});assert.equal(p.status,0,p.stderr);return p.stdout.trim();};
const red:string[]=[];
for(const item of fixture.drafts){const actual=run(["--draft",item.input]);assert.equal(actual,item.candidate,item.id);if(actual!==item.candidate)red.push(item.id);}
assert.deepEqual(red,[],"live draft differs from candidate");
for(const item of fixture.refusals)assert.equal(run(["--refusal",item.outcome]),item.code,item.outcome);
console.log(`${fixture.drafts.length} exact live draft cases and ${fixture.refusals.length} refusal mappings pass; ${red.length} deliberate list-text gaps remain: ${red.join(", ")}`);
console.log("Formula parsing and Fault storage are simulated; this is not Store, hosted UI or Excel execution.");
