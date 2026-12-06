import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import fixture from "./🔣️.json" with {type:"json"};

test("private retained emitter borrows the actual Host and validates its captured compiler origin",async()=>{
 expect(new Ajv().validate({type:"object",required:["version","cases"],additionalProperties:false,properties:{version:{const:1},cases:{type:"array",minItems:5}}},fixture)).toBe(true);
 const text=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("retained-emitter.ts",text,ts.ScriptTarget.Latest,true),fn=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withRetainedHubDescriptorEmitterV1");expect(fn).toBeDefined();
 const code=ts.transpileModule(fn!.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText.replaceAll("export ",""),db=new Database(":memory:");
 try{for(const row of fixture.cases){const invocation={},control={},host={},source={root:"/cut",digest:"a".repeat(64)},request={},events:string[]=[];
  const ports={withRetainedLocalHubSourceV1:async(_:unknown,__:unknown,body:Function)=>{if(!row.host)throw Error("host");events.push("source");return body(source);},withLocalHubHostTaskV1:async(_:unknown,__:unknown,body:Function)=>body({workspace:"/workspace",invocation,control}),readNativeCallerAuthorityV1:()=>({original:{buildMode:row.mode}}),issueDescriptorEmitterReleaseRequestV1:()=>request,withPrivateReleaseDescriptorEmitterV1:async(w:unknown,i:unknown,c:unknown,root:unknown,r:unknown,body:Function)=>{expect([w,i,c,root,r]).toEqual(["/workspace",invocation,control,"/cut",request]);events.push("private");if(row.origin!=="selected"||row.stale)throw Error("receipt");return body({});}};
  const run=new Function(...Object.keys(ports),code+";return withRetainedHubDescriptorEmitterV1;")(...Object.values(ports));let consumed=false;
  const expected=Boolean(db.query("select ? and ?='release' and ?='selected' and not ?").values(Number(row.host),row.mode,row.origin,Number(row.stale))[0]![0]);expect(expected).toBe(row.accept);
  const task=run(host,control,async()=>{consumed=true;});if(expected)await expect(task).resolves.toBeUndefined();else await expect(task).rejects.toThrow();expect(consumed).toBe(expected);if(row.host&&row.mode!=="release")expect(events).not.toContain("private");
 }}finally{db.close();}
});
