import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {relative,sep} from "node:path";
import ts from "typescript";
import fixture from "./🔣️.json" with {type:"json"};
import {withRetainedHubComponentClaimV1} from "../🟦️.ts";

test("forged Host cannot request a retained component claim",()=>expect(()=>withRetainedHubComponentClaimV1({} as never,{} as never,new Set(["held"]),async()=>{})).toThrow("Actual live local Hub Host required"));

test("retained Host selects and seals its own exact Cargo batch before borrowing",async()=>{
 expect(new Ajv().validate({type:"object",required:["version","cases"],additionalProperties:false,properties:{version:{const:1},cases:{type:"array",minItems:4}}},fixture)).toBe(true);
 const text=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("hub.ts",text,ts.ScriptTarget.Latest,true),fn=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withRetainedHubComponentClaimV1");if(!fn)throw Error("Host component issuer required");const code=ts.transpileModule(fn.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText.replaceAll("export ",""),db=new Database(":memory:");
 try{for(const row of fixture.cases){const invocation={},control={},phase={leaseControl:control},source={root:"/cut",digest:"a".repeat(64)},held={},batch={},pending={},claim={},events:string[]=[];
  const ports={relative,sep,process,withRetainedLocalHubSourceV1:async(_:unknown,__:unknown,body:Function)=>{if(!row.host)throw Error("host");events.push("source");return body(source);},withLocalHubHostTaskV1:async(_:unknown,__:unknown,body:Function)=>body({workspace:"/workspace",invocation,control}),readNativeCallerAuthorityV1:()=>({original:{buildMode:row.mode},codeRoot:"/code"}),componentSnapshotPlanV1:()=>({passes:[{manifest:"/workspace/Cargo.toml",packages:[{name:"held"}]}]}),scriptInvocationEnvironment:()=>({}),withRepositoryCargoPreparationV1:async(_w:unknown,_r:unknown,_i:unknown,_c:unknown,_e:unknown,body:Function)=>{events.push("prepare-open");const value=await body({},phase);events.push("prepare-closed");return value;},repositoryCargoPreparationStorageV1:()=>({}),withPreparedNativeCargoBatchV1:async(_w:unknown,rows:unknown,_i:unknown,_s:unknown,_p:unknown,body:Function)=>{expect(rows).toEqual([{manifest:"Cargo.toml",packages:["held"]}]);events.push("batch-open");const value=await body(held,batch);events.push("batch-closed");return value;},prepareRetainedComponentClaimV1:(_i:unknown,actual:unknown,_c:unknown,h:unknown,b:unknown,selection:Set<string>)=>{expect(actual).toEqual({sourceRoot:"/cut",sourceDigest:source.digest});expect([h,b,[...selection]]).toEqual([held,batch,["held"]]);events.push("pending");return pending;},sealRetainedComponentClaimV1:(actual:unknown)=>{expect(actual).toBe(pending);events.push("seal");return claim;},withRetainedComponentClaimV1:async(actual:unknown,_i:unknown,_c:unknown,body:Function)=>{expect(actual).toBe(claim);events.push("borrow");return body(claim);}};
  const run=new Function(...Object.keys(ports),code+";return withRetainedHubComponentClaimV1;")(...Object.values(ports));let called=false;const expected=Boolean(db.query("select ? and ?='release' and ?").values(Number(row.host),row.mode,Number(row.plugins))[0]![0]);expect(expected).toBe(row.accept);const action=run({},control,new Set(row.plugins?["held"]:[]),async()=>{called=true;});if(expected){await expect(action).resolves.toBeUndefined();expect(events).toEqual(["source","prepare-open","batch-open","pending","batch-closed","seal","prepare-closed","borrow"]);}else await expect(action).rejects.toThrow();expect(called).toBe(expected);
 }}finally{db.close();}
});
