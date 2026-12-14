import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import fixture from "./control.json" with {type:"json"};

test("retained Hub font passes the exact host task control to the overlay",async()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("font.ts",source,ts.ScriptTarget.Latest,true),fn=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withRetainedHubFontArtifactV1");if(!fn)throw Error("Actual Hub font owner required");
 const code=ts.transpileModule(fn.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText.replace("export function","function"),db=new Database(":memory:"),invocation={capabilities:{}},parent={id:"host-task",signal:new AbortController().signal},outer={},digest="a".repeat(64),stop=Error("checked overlay boundary");
 const ports={withRetainedLocalHubSourceV1:async(_:unknown,__:unknown,body:Function)=>body({root:"/snapshot",digest}),withLocalHubHostTaskV1:async(_:unknown,__:unknown,body:Function)=>body({workspace:"/workspace",invocation,control:parent}),withExistingCheckoutSnapshotV1:async(_:unknown,__:unknown,signal:unknown,body:Function)=>{expect(signal).toBe(parent.signal);return body({digest});},readNativeCallerAuthorityV1:()=>({original:{buildMode:"release"}}),withRetainedSourceCutPreparationOverlayV1:async(_:unknown,__:unknown,___:unknown,actualDigest:string,actual:typeof parent,body:unknown)=>{expect(actualDigest).toBe(digest);expect(actual).toBe(parent);expect(typeof body).toBe("function");expect(db.query("select ? = ?").values(actual.id,fixture.expectedControl)[0]![0]).toBe(1);throw stop;}};
 try{const run=new Function(...Object.keys(ports),code+";return withRetainedHubFontArtifactV1;")(...Object.values(ports));await expect(run({},outer,async()=>{})).rejects.toBe(stop);}finally{db.close();}
});
