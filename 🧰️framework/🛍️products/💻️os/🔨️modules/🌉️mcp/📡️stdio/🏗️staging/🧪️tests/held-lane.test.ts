import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import ts from "typescript";
import vectors from "./held-lane.json" with {type:"json"};
test("held MCP source reaches product admission with its exact live lane",async()=>{
 const text=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("stage.ts",text,ts.ScriptTarget.Latest,true),fn=tree.statements.find(x=>ts.isFunctionDeclaration(x)&&x.name?.text==="buildMcpArtifactV1");if(!fn)throw Error("producer absent");
 const code=ts.transpileModule(fn.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText.replaceAll("export ","");
 using db=new Database(":memory:");
 for(const row of vectors){const events:string[]=[],invocation={capabilities:row.inherited?{sourceRoot:"/cut"}:{}},control={signal:new AbortController().signal},lane={},handle={},digest="a".repeat(64);let seen:any;
  const ports={resolve:(...x:string[])=>x.join("/").replace(/\/+/gu,"/"),producer:{manifest:"Cargo.toml",package:"mcp",binary:"mcp",sourcesRecord:"records"},readNativeCallerAuthorityV1:()=>({sourceRoot:"/cut",original:{}}),sameCallerCheckoutV1:()=>true,checkoutSnapshotPathV1:()=>"/cut/Cargo.toml",checkResourceLeaseControl:()=>{},mcpGeneratedPrerequisiteRequestsV1:()=>[],requireHeldMcpCheckoutV1:(value:unknown,owner:unknown,phase:unknown)=>{expect([value,owner,phase]).toEqual([handle,invocation,control]);return{workspace:"/workspace",sourceRoot:"/cut",sourceDigest:digest}},withExistingCheckoutSnapshotV1:async(_:unknown,__:unknown,___:unknown,body:Function)=>body({root:"/cut",digest}),withOrdinaryDescriptorLaneV1:async(workspace:string,source:string,actual:string,owner:unknown,phase:unknown,body:Function)=>{expect([workspace,source,actual,owner,phase]).toEqual(["/workspace","/cut",digest,invocation,control]);events.push("hold");try{return await body(lane)}finally{events.push("release")}},buildAdmittedCargoArtifactsV1:async(_path:unknown,_args:unknown,_root:unknown,request:any)=>{events.push("build");seen=request},scriptInvocationEnvironment:()=>({}),verifyCapturedCargoArtifactsV1:()=>{}};
  const build=new Function(...Object.keys(ports),code+";return buildMcpArtifactV1;")(...Object.values(ports));await build("/workspace",invocation,control,()=>{},row.inherited?undefined:{checkout:handle});
  expect(seen.sourceRoot).toBe("/cut");expect(seen.artifactLaneOrdinary).toBe(lane);expect(seen.liveSourceOrigin).toBeUndefined();expect(events).toEqual(row.events);expect(db.query("select json_group_array(value) events from json_each(?)").get(JSON.stringify(row.events))).toEqual({events:JSON.stringify(events)});
 }
});
