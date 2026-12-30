import assert from "node:assert/strict";
import ts from "typescript";
import {Database} from "bun:sqlite";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
const owner=process.argv[2],lib="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const siteOwner=await import(pathToFileURL(resolve(lib,"📥️caller/🎯️site-task/🟦️.ts")).href);
const tree=ts.createSourceFile("backend.ts",await Bun.file(owner).text(),ts.ScriptTarget.Latest,true);
let source;
const walk=node=>{if(ts.isVariableDeclaration(node)&&node.name.getText(tree)==="scope"&&node.initializer&&ts.isArrowFunction(node.initializer))source=node.initializer.getText(tree);ts.forEachChild(node,walk);};walk(tree);
assert(source);
let injected=source;
for(const [path,name] of [["../../../📥️caller/🎯️site-task/🟦️.ts","site"],["../../../📥️caller/🎯️flow-task/🟦️.ts","flow"]]){
 const from="await import("+JSON.stringify(path)+")";
 assert.equal(injected.split(from).length,2);
 injected=injected.replace(from,"await load("+JSON.stringify(name)+")");
}
const names=["orchestration","readIssuedScriptProcessEnvelopeV1","invocation","phase","root","base","body","load","issued","both"];
const js=ts.transpileModule("const scoped="+injected+";",{compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext}}).outputText;
const make=new Function(...names,js+"\nreturn scoped;");
const cases=await Bun.file(new URL("dwg-semio-site-scope-cases.json",import.meta.url)).json();
const db=new Database(":memory:");
try{
 for(const row of cases){
  const events=[];
  const selected={project:row.project,target:row.target,...row.configuration?{configuration:row.configuration}:{}};
  const task={...selected,id:selected.project+":"+selected.target,definition:{execution:{}} ,args:[]};
  const context={...row.siteGrant?{siteSourceGrant:{target:row.siteGrant}}:{},...row.flowGrant?{flowSourceGrant:{producer:row.flowGrant}}:{}};
  const expected=db.query("select case when ?1=?2 then 'flow' when ?3 is null then 'ordinary' when ?3=?2 and ?4='@semio-tech/framework-os-dev' and (?5 is null or ?5='release') then 'site' else 'refused' end AS route").get(row.flowGrant,task.id,row.siteGrant,row.project,row.configuration);
  assert.equal(expected.route,row.route,row.label);
  const scope=make({buildOrchestrationDelegatesV1:()=>false},()=>({capabilities:context}),{},{},".",()=>({}),()=>{},async(which)=>which==="site"?{
    isExactSiteTaskV1:siteOwner.isExactSiteTaskV1,withBuildSiteTaskEnvironmentV1:async(...a)=>{
      assert.equal(a.length,9,row.label);
      assert.deepEqual(a[3],selected,row.label);
      events.push("site");
    }
  }:{withBuildFlowTaskEnvironmentV1:async()=>events.push("flow")},()=>{events.push("ordinary");return{};},en=>en);
  if(row.route==="refused")await assert.rejects(scope(task,()=>{}),/prerequisite producer custody is unavailable/u);
  else await scope(task,()=>{});
  assert.deepEqual(events,row.route==="refused"?[]:[row.route],row.label);
 }
}finally{db.close();}
console.log(cases.length+" Semio task-scope cases and independent SQLite route predictions passed");