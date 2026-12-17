import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import fixture from "./🔣️retained-hub-preflight.json" with {type:"json"};
import {rootDevHubRequestV1} from "../../🌱️birth/🌐️hub-request/🟦️.ts";

test("retained Hub preflights before overlay creation and releases the cut on refusal",async()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("cut.ts",source,ts.ScriptTarget.Latest,true),fn=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withRetainedPreparationOverlayV1");
 if(!fn)throw Error("retained preparation required");
 const code=ts.transpileModule(fn.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const {failure,events:expected} of fixture.cases){
  const events:string[]=[],digest="a".repeat(64),control={signal:new AbortController().signal},cut={},overlay={},cuts=new WeakMap<object,unknown>();
  const ports={rootDevHubRequestV1,join:(...parts:string[])=>parts.join("/"),checkoutSnapshotBaseV1:()=>"/snapshots",checkoutSnapshotIdV1:()=>"id",withIssuedResourceControlV1:async(_:unknown,__:unknown,___:unknown,body:Function)=>body(control),withExistingCheckoutSnapshotV1:async(_:unknown,__:unknown,___:unknown,body:Function)=>{events.push("hold");try{return await body({digest});}finally{events.push("release");}},captureOwnedPlaygroundSourceCutV1:async()=>{events.push("cut");cuts.set(cut,{});return cut;},preflightOwnedPlaygroundSourceOverlayV1:async()=>{events.push("preflight");if(failure)throw Error("invalid path");},withOwnedPlaygroundSourceOverlayV1:async(_:unknown,__:unknown,___:unknown,body:Function)=>{events.push("overlay");return body(overlay,control);},recheckRetainedPlaygroundPreparationOverlayV1:async()=>{events.push("recheck");},checkResourceLeaseControl:()=>{},cuts};
  const run=new Function(...Object.keys(ports),code+";return withRetainedPreparationOverlayV1;")(...Object.values(ports));
  const result=run("/workspace",{},["dev","hub","http://127.0.0.1:8080","--source-cut="+digest],digest,false,async()=>{events.push("body");});
  if(failure)await expect(result).rejects.toThrow("invalid path");else await expect(result).resolves.toBeUndefined();
  const copied=Boolean(db.query("select ? = 0").values(Number(failure))[0]![0]);expect(events.includes("overlay")).toBe(copied);expect(events).toEqual(expected);expect(cuts.has(cut)).toBe(false);
 }}finally{db.close();}
});
