import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import ts from "typescript";
import fixture from "./factory-claim.json" with {type:"json"};
import {withRetainedHubFactoryClaimV1} from "../🟦️.ts";

test("forged Host cannot request a factory claim",()=>expect(()=>withRetainedHubFactoryClaimV1({} as never,{} as never,new Set(["pdf"]),async()=>{})).toThrow("Actual live local Hub Host required"));

test("Hub factory claim remains inside the held host and source",async()=>{
 const schema={type:"object",required:["version","cases"],additionalProperties:false,properties:{version:{const:1},cases:{type:"array",items:{type:"object",required:["name","accepted"],additionalProperties:false,properties:{name:{type:"string"},accepted:{type:"boolean"}}}}}};
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 const sourceText=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("hub.ts",sourceText,ts.ScriptTarget.Latest,true),node=tree.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="withRetainedHubFactoryClaimV1");
 expect(node).toBeDefined();const code=ts.transpileModule(node!.getText(tree).replace(/^export /u,"")+";return withRetainedHubFactoryClaimV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const row of fixture.cases){
  const host={},control={},refined={},invocation={capabilities:{}},source={root:"/cut",digest:"a".repeat(64)},claim={},events:string[]=[];let active=false;
  const ports={withRetainedLocalHubSourceV1:async(h:unknown,c:unknown,body:Function)=>{expect(h).toBe(host);expect(c).toBe(control);if(row.name==="host")throw Error("host");active=true;events.push("source");try{return await body(source);}finally{active=false;events.push("source-close");}},withLocalHubHostTaskV1:async(h:unknown,c:unknown,body:Function)=>{expect(h).toBe(host);expect(c).toBe(control);return body({workspace:"/work",invocation,control});},readNativeCallerAuthorityV1:()=>({original:{buildMode:row.name==="mode"?"prototype":"release"}}),withPreparedRetainedComponentFactoryClaimV1:async(w:unknown,i:unknown,actual:unknown,selection:Set<string>,body:Function)=>{expect(active).toBe(true);expect(w).toBe("/work");expect(i).toBe(invocation);expect(actual).toEqual({sourceRoot:source.root,sourceDigest:source.digest});expect([...selection]).toEqual(["pdf"]);if(row.name==="issuer")throw Error("issuer");events.push("borrow");return body(claim,refined);}},fn=new Function(...Object.keys(ports),code)(...Object.values(ports));let accepted=true;
  try{await fn(host,control,new Set(row.name==="empty"?[]:["pdf"]),async(actual:unknown,context:any)=>{expect(active).toBe(true);expect(actual).toBe(claim);expect(context.control).toBe(refined);events.push("consume");if(row.name==="consumer")throw Error("consumer");});}catch{accepted=false;}
  const oracle=Boolean(db.query("select ? = \"exact\"").values(row.name)[0]![0]);expect(accepted,row.name).toBe(oracle);expect(oracle).toBe(row.accepted);expect(active).toBe(false);if(!["exact","consumer"].includes(row.name))expect(events).not.toContain("consume");
 }}finally{db.close();}
});
