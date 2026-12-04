import {expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
import {declareBuildTestEnvelopeV1} from "../../../../../🧪️testing/📥️invocation/🟦️.ts";

declareBuildTestEnvelopeV1({owner:"test:stage-storage-scope",maximumElapsedMilliseconds:120000,capabilities:{artifacts:true}});

test("the real driver enters the stage storage guard before describe",async()=>{
 const {artifacts,runStub,stubCargo,stubWorkspace}=await import("../🎭️stub/🟦️.ts"),root=mkdtempSync(join(artifacts,"sg-")),events:string[]=[];
 try { const pass=stubWorkspace(root,"",["comp-a"],"release");
  const result=await runStub(root,{version:1,passes:[pass]},stubCargo(root),{stages:()=>[{name:"describe",capacity:"single",after:[],run:async()=>{events.push("describe");}}]});
  expect(result.failed).toEqual([]);expect(result.staged).toEqual(["comp-a:release"]);expect(events).toEqual(["describe"]);
 } finally {rmSync(root,{recursive:true,force:true});}
},120000);
