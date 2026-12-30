/** 🧪 Exercises the ticket-only list scope and source-state prototype. */
import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {readFileSync, mkdirSync} from "node:fs";
import {dirname, join} from "node:path";
import {fileURLToPath} from "node:url";
const here=dirname(fileURLToPath(import.meta.url));
const fixture=JSON.parse(readFileSync(join(here,"data-validation-list-scope-cases.json"),"utf8"));
const out=join(here,"🗑️generated","list-scope-prototype");mkdirSync(out,{recursive:true});
const cargoHome=process.env.CARGO_HOME ?? join(process.env.HOME ?? process.env.USERPROFILE ?? "",".cargo");
const rustc=join(cargoHome,"bin",process.platform==="win32"?"rustc.exe":"rustc");
const exe=join(out,process.platform==="win32"?"scope.exe":"scope");
const build=spawnSync(rustc,["+nightly-2026-07-20","--edition=2024","-O",join(here,"data-validation-list-scope-prototype.rs"),"-o",exe],{encoding:"utf8",timeout:120_000});
assert.equal(build.status,0,build.stderr||String(build.error));
const run=(args:string[])=>{const p=spawnSync(exe,args,{encoding:"utf8",timeout:10_000});assert.equal(p.status,0,p.stderr);return p.stdout.trim();};
for(const item of fixture.cases){
 const rules=item.rules.flatMap((rule:any)=>[rule.scope,rule.formula,String(rule.show),rule.style,String(rule.allow),rule.type,String(rule.markup),String(rule.formula2)]);
 assert.equal(run(["--scope",item.target,item.draft.kind,item.draft.value===null?"":String(item.draft.value),String(item.rules.length),...rules]),item.expected,item.id);
}
for(const item of fixture.lifecycle) assert.deepEqual(run(["--lifecycle",...item.events]).split(","),item.expected,item.id);
console.log(`${fixture.cases.length} scope cases and ${fixture.lifecycle.length} lifecycle cases pass; this is not Store or Excel execution`);
console.log(run(["--measure"]));
