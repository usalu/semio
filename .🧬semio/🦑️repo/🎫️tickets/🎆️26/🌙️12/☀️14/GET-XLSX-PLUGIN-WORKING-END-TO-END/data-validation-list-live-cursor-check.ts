/** 🧪 Runs list cases against unmodified live cursor source with simulated XML value ports. */
import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {readFileSync, mkdirSync, writeFileSync} from "node:fs";
import {dirname, join, resolve} from "node:path";
import {fileURLToPath} from "node:url";
const here=dirname(fileURLToPath(import.meta.url));
const root=resolve(here,"../../../../../../..");
const folder=join(root,"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/📘️workbook");
const paths={__VALIDATION__:join(folder,"validation.rs"),__AGGREGATION__:join(folder,"validation-cursor.rs"),__XML_CURSOR__:join(folder,"validation-xml-cursor.rs")};
const fixture=JSON.parse(readFileSync(join(here,"data-validation-list-scope-cases.json"),"utf8"));
const out=join(here,"🗑️generated","list-live-cursor"); mkdirSync(out,{recursive:true});
let source=readFileSync(join(here,"data-validation-list-live-cursor-template.rs"),"utf8");
for(const [token,path] of Object.entries(paths)) {
 source=source.replace(token,JSON.stringify(path));
 console.log(`${token} ${createHash("sha256").update(readFileSync(path)).digest("hex")}`);
}
writeFileSync(join(out,"main.rs"),source);
const cargoHome=process.env.CARGO_HOME??join(process.env.HOME??process.env.USERPROFILE??"",".cargo");
const rustc=join(cargoHome,"bin",process.platform==="win32"?"rustc.exe":"rustc");
const exe=join(out,process.platform==="win32"?"cursor.exe":"cursor");
const build=spawnSync(rustc,["+nightly-2026-07-20","--edition=2024",join(out,"main.rs"),"-o",exe],{encoding:"utf8",timeout:120_000});
assert.equal(build.status,0,build.stderr||String(build.error));
const red:string[]=[];
for(const item of fixture.cases){
 const rules=item.rules.flatMap((rule:any)=>[rule.scope,rule.formula,String(rule.show),rule.style,String(rule.allow),rule.type,String(rule.markup),String(rule.formula2)]);
 const run=spawnSync(exe,[item.target,item.draft.kind,item.draft.value===null?"":String(item.draft.value),String(item.rules.length),...rules],{encoding:"utf8",timeout:10_000});
 assert.equal(run.status,0,`${item.id}: ${run.stderr}`);
 const [actual,turns]=run.stdout.trim().split("|");
 assert(Number(turns)>0 && Number(turns)<=item.rules.length+5,`${item.id}: unexpected turn count`);
 if(actual!==item.expected)red.push(item.id);
}
const expected=["accept-plus-unrelated-dynamic","reject-plus-unrelated-range","target-name-disabled","target-range-default-alert","multiple-ranges","disabled-long-expression","unrelated-long-expression","disabled-long-target"];
assert.deepEqual(red.sort(),expected.sort(),"live cursor baseline changed");
console.log(`${fixture.cases.length} live-source cases exercised; ${red.length} deliberately fail the proposed list contract: ${red.join(", ")}`);
console.log("Minimal XML data ports are simulated; this is not Store, hosted UI or Excel execution.");
