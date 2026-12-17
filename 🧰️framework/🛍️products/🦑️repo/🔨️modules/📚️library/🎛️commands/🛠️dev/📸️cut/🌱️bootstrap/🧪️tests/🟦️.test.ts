import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {heldRuntimePlaygroundRequestV1,heldRuntimeExecRequestV1,requireHeldRuntimeExecTokenV1,type HeldRuntimeBootstrapV1} from "../🟦️.ts";
import rows from "./🔣️.json" with {type:"json"};
import execCases from "./exec.json" with {type:"json"};
import frames from "./frames.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import Ajv from "ajv";
import {AsyncResource} from "node:async_hooks";
import {createScriptProcessEnvelope,requireIssuedScriptInvocationV1,withScriptProcessEnvelope} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

test("the held-runtime parent selects only an explicit retained React prototype request",()=>{
 const db=new Database(":memory:");
 try{for(const row of rows){const argv=["dev","playground","stdio-pdf-1-7",row.renderer,row.profile,"--source-cut="+row.digest],oracle=db.query("select ?='react' and ?='prototype' and length(?3)=64 and ?3 not glob '*[^0-9a-f]*' as valid").get(row.renderer,row.profile,row.digest) as {valid:number};expect(heldRuntimePlaygroundRequestV1(argv)).toBe(row.valid);expect(Boolean(oracle.valid)).toBe(row.valid);}}finally{db.close();}
});

test("runtime parent frames satisfy the same closed law as AJV",()=>{const ajv=new Ajv();for(const row of frames){expect(validateJsonSchemaSubset(schema.$defs.Frame,row.frame).length===0).toBe(row.valid);expect(ajv.validate(schema.$defs.Frame,row.frame)).toBe(row.valid);}});

test("held exec accepts only a selected exec with a child command",async()=>{const db=new Database(":memory:");try{for(const row of execCases){const entries=JSON.stringify(row.argv),oracle=db.query("select json_extract(?1,'$[0]')='repo' and exists(select 1 from json_each(?1) where value='exec') and exists(select 1 from json_each(?1) where value='--' and cast(key as integer)<json_array_length(?1)-1) as valid").get(entries) as {valid:number};expect(await heldRuntimeExecRequestV1(row.argv,{SEMIO_BUILD_TOOL:"semio"})).toBe(row.valid);expect(Boolean(oracle.valid)).toBe(row.valid);}}finally{db.close();}});

test("an invented exec token cannot select a code root",()=>{expect(()=>requireHeldRuntimeExecTokenV1(Object.freeze({}) as HeldRuntimeBootstrapV1,process.cwd(),execCases[0]!.argv)).toThrow("Exact held repository exec scope required");});

test("the build CLI rejects an invented held exec root before admission",async()=>{const {runBuildCliV1}=await import("../../../../../🏗️build/📜️script.ts");await expect(runBuildCliV1(process.cwd(),execCases[0]!.argv,{},Object.freeze({}) as HeldRuntimeBootstrapV1)).rejects.toThrow("Exact held repository exec scope required");});

test("pre-receive async scope issues a distinct root while the parent remains live",async()=>{
 const root=new AsyncResource("test-held-runtime-fresh-root"),envelope=(owner:string)=>createScriptProcessEnvelope({version:1,owner,maximumElapsedMilliseconds:0},{owner},Date.now());
 try{await withScriptProcessEnvelope(envelope("test-runtime-parent"),async parent=>{
  await expect(withScriptProcessEnvelope(envelope("test-runtime-child"),async()=>{})).rejects.toThrow("Nested Original process envelope");
  await root.runInAsyncScope(()=>withScriptProcessEnvelope(envelope("test-runtime-child"),async child=>{requireIssuedScriptInvocationV1(parent);requireIssuedScriptInvocationV1(child);expect(child).not.toBe(parent);}));
  requireIssuedScriptInvocationV1(parent);
 });}finally{root.emitDestroy();}
});
