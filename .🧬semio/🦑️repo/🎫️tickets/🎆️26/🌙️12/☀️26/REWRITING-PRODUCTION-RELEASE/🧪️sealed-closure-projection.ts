import {readFileSync as read} from "node:fs";
import {Database} from "bun:sqlite";
import assert from "node:assert/strict";
import {readSealedSelectionV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🔭️sealed-selection/🟦️.ts";
import fixtures from "./🧪️sealed-closure-projection.json" with {type:"json"};
const source=read("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🟦️.ts","utf8");
const first=source.indexOf("async function readSealedSelectedGraphV1("),end=source.indexOf("\n\n\n/**",first);
assert(first>=0&&end>first);
const isolated=source.slice(first,end).replace('await import("../📥️inference/🟨️.mjs")',"ports.provider").replace('await import("../../🧭️selection/📥️closure/🟦️.ts")',"ports.prerequisites");
const compiled=new Bun.Transpiler({loader:"ts"}).transformSync(isolated);
const ports={
 readBuildGraphSelectionV1:(input:unknown)=>input,buildGraphGenerationReadV1:()=>true,boundGenerationPinV1:()=>undefined,
 provider:{readBuildOwnerRegistrySourceV1:()=>JSON.stringify({owners:[{name:"registry",root:"registry"}],catalogProviders:[]})},
 buildGraphAuthorityRootV1:(root:string)=>root,readBuildOwnerRegistryV1:(input:unknown)=>input,
 selectLiteralBuildProjectsV1:()=>["registry"],readSealedSelectionV1,generationHostV1:()=>undefined,
 loadGenerationGraphV1:(_:unknown,options:{selection:unknown})=>({graph:{projects:{registry:{root:"registry"}},admission:{selection:options.selection}}}),
 checkScriptInvocation:()=>undefined,checkResourceLeaseControl:()=>undefined,
};
const instantiate=new Function("ports",...Object.keys(ports),compiled+"\nreturn readSealedSelectedGraphV1;");
using db=new Database(":memory:");
const oracle=db.query<{task:string},[string]>("SELECT json_extract(value,'$.project')||':'||json_extract(value,'$.target')||CASE WHEN json_extract(value,'$.configuration') IN ('prototype','release') THEN ':'||json_extract(value,'$.configuration') ELSE '' END AS task FROM json_each(COALESCE(json_extract(?1,'$.roots'),json_extract(?1,'$.tasks'),'[]'))");
for(const fixture of fixtures){
 const task=oracle.get(JSON.stringify(fixture.selection))?.task??null;
 assert.equal(task,fixture.task);
 const calls:{mode:string;tasks:string[];excludeDependencies:boolean}[]=[];
 const prerequisites={selectedBuildPrerequisitesV1:async (_:unknown,request:typeof calls[number])=>{
  calls.push(request);
  if(!fixture.served)throw Error("required composition owner missing");
  return [{project:"registry"}];
 }};
 const load=instantiate({...ports,prerequisites},...Object.values(ports));
 const graph=await load(".",{control:{signal:new AbortController().signal}},{},{selection:fixture.selection});
 assert.equal(graph!==undefined,fixture.served,fixture.selection.kind);
 assert.deepEqual(calls.map(row=>({mode:row.mode,tasks:row.tasks,exclude:row.excludeDependencies})),
  task===null?[]:["prototype","release"].slice(0,fixture.served?2:1).map(mode=>({mode,tasks:[task],exclude:fixture.exclude})));
}
console.log("Verified task requests and sealed-read outcomes for",fixtures.length,"selection kinds");
