import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import ts from "typescript";
import {readFileSync} from "node:fs";
import * as api from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import rows from "./cancellation.json" with {type:"json"};
import schema from "./cancellation.schema.json" with {type:"json"};

test("Cargo preparation binds caller cancellation to the issued phase",async()=>{
 expect(new Ajv({strict:true}).validate(schema,rows)).toBe(true);
 const file=new URL("../🟦️.ts",import.meta.url),source=ts.createSourceFile(file.pathname,readFileSync(file,"utf8"),ts.ScriptTarget.Latest,true),calls:ts.CallExpression[]=[];
 const visit=(node:ts.Node)=>{if(ts.isCallExpression(node)&&node.expression.getText(source)==="createIssuedResourceControlV1"&&node.arguments[1]?.getText(source)==='"native:cargo-tool-entry"')calls.push(node);ts.forEachChild(node,visit);};visit(source);
 expect(calls).toHaveLength(1);expect(calls[0]!.arguments[3]?.getText(source)).toBe("signal");
 const db=new Database(":memory:");
 try{for(const row of rows){
  const oracle=db.query("select case when ?1 <> 'none' or ?2 <> 'none' then 1 else 0 end cancelled, case when ?1 <> 'none' then 'caller' when ?2 <> 'none' then 'parent' else null end reason").get(row.caller,row.parent) as {cancelled:number;reason:string|null};
  expect({cancelled:!!oracle.cancelled,reason:oracle.reason}).toEqual({cancelled:row.cancelled,reason:row.reason});
  const caller=new AbortController(),parent=new AbortController(),callerReason=Error("caller"),parentReason=Error("parent");let actual:AbortSignal|undefined;
  if(row.caller==="before")caller.abort(callerReason);
  const envelope=api.createScriptProcessEnvelope({version:1,owner:"fixture:cargo-cancellation:"+row.name,maximumElapsedMilliseconds:0},{},Date.now());
  try{await api.withScriptProcessEnvelope(envelope,original=>api.withScriptInvocationSignalV1(original,parent.signal,async issued=>{
   const control=api.createIssuedResourceControlV1(issued,"fixture:cargo-tool",0,caller.signal);actual=control.signal;
   if(row.caller==="after")caller.abort(callerReason);if(row.parent!=="none")parent.abort(parentReason);
   expect(actual.aborted).toBe(row.cancelled);if(row.reason)expect(actual.reason).toBe(row.reason==="caller"?callerReason:parentReason);
  }));}catch(error){if(!parent.signal.aborted)throw error;}
  expect(actual).toBeDefined();
 }}finally{db.close();}
});

test("pre-aborted dependency calls refuse before spawning",async()=>{
 const {runTool}=await import("../🟦️.ts"),stop=new AbortController(),reason=Error("pre-aborted");stop.abort(reason);
 await expect(runTool("cargo",[],process.cwd(),stop.signal,false,{},()=>{throw Error("storage accessed")})).rejects.toBe(reason);
 await expect(runTool("unused",[],process.cwd(),stop.signal,false,{},()=>{throw Error("storage accessed")})).rejects.toBe(reason);
});

test("running dependency child stops on cancellation",async()=>{
 const {runTool}=await import("../🟦️.ts"),stop=new AbortController(),reason=Error("owned stop");
 const timer=setTimeout(()=>stop.abort(reason),50);
 try{await expect(runTool(process.execPath,["-e","setInterval(()=>{},1000)"],process.cwd(),stop.signal,"ignore",process.env,()=>{throw Error("storage accessed")})).rejects.toBe(reason);}finally{clearTimeout(timer);}
},10000);
