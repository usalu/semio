import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import fixture from "./retained-control.json" with {type:"json"};

test("retained preparation carries the restricted store phase into its overlay",async()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("cut.ts",source,ts.ScriptTarget.Latest,true),fn=tree.statements.find((node):node is ts.FunctionDeclaration=>ts.isFunctionDeclaration(node)&&node.name?.text==="withRetainedPreparationOverlayV1");
 if(!fn)throw Error("Actual retained overlay scope required");
 const code=ts.transpileModule(fn.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText,db=new Database(":memory:"),parent={name:"store",signal:new AbortController().signal},phase={name:"retained",signal:parent.signal},cut={sourceRoot:"/cut",sourceDigest:"a".repeat(64)},overlay={},cuts=new WeakMap<object,unknown>();
 db.run("create table controls (name text, parent text)");db.run("insert into controls values ('store',null),('retained','store')");
 const ports={requireIssuedResourceControlInvocationV1:()=>{},withRequestedIssuedResourceControlV1:async(actual:unknown,ms:number,body:Function)=>{expect(actual).toBe(parent);expect(ms).toBe(0);return body(phase);},withIssuedResourceControlV1:()=>{throw Error("Retained preparation discarded its restricted parent");},checkoutSnapshotBaseOfV1:()=>"/snapshot",checkoutSnapshotIdV1:()=>"id",join:(...parts:string[])=>parts.join("/"),withExistingCheckoutSnapshotV1:async(_:unknown,__:unknown,signal:unknown,body:Function)=>{expect(signal).toBe(parent.signal);return body({digest:cut.sourceDigest});},captureOwnedPlaygroundSourceCutV1:async()=>cut,withOwnedPlaygroundSourceOverlayV1:async(_:unknown,__:unknown,actual:unknown,body:Function)=>body(overlay,actual),recheckRetainedPlaygroundPreparationOverlayV1:async()=>{},checkResourceLeaseControl:()=>{},cuts};
 try{const run=new Function(...Object.keys(ports),code+";return withRetainedPreparationOverlayV1;")(...Object.values(ports)),body=async(_:unknown,__:unknown,actual:typeof phase)=>{const ancestors=db.query("with recursive lineage(name,parent) as (select name,parent from controls where name=? union all select c.name,c.parent from controls c join lineage l on c.name=l.parent) select name from lineage order by name").values(actual.name).map(row=>row[0]);expect(ancestors).toEqual([...fixture.expectedAncestors].sort());};await (fn.parameters.length===6?run("/workspace",{},[],cut.sourceDigest,true,body):run("/workspace",{},[],cut.sourceDigest,true,parent,body));}finally{db.close();}
});
