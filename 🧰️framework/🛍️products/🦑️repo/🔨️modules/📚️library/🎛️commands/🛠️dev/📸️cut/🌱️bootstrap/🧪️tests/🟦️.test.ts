import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {heldRuntimePlaygroundEntryV1,heldRuntimePlaygroundRequestV1,heldRuntimeExecRequestV1,requireHeldRuntimeExecTokenV1,type HeldRuntimeBootstrapV1} from "../🟦️.ts";
import rows from "./🔣️.json" with {type:"json"};
import dispatch from "./dispatch.json" with {type:"json"};
import dispatchSchema from "./dispatch-schema.json" with {type:"json"};
import {readFileSync} from "node:fs";
import {join} from "node:path";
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

test("physical bound clone matches its held digest",async()=>{
 const {mkdtempSync,mkdirSync,rmSync,writeFileSync}=await import("node:fs"),{tmpdir}=await import("node:os"),{join,dirname}=await import("node:path"),{createHash}=await import("node:crypto"),{captureCheckoutSnapshotV1}=await import("../../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"),{verifyHeldRuntimeCloneV1}=await import("../🟦️.ts"),rows=(await import("./physical.json")).default;
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"held-proof-")),live=join(root,"live"),other=join(root,"other"),db=new Database(":memory:");
 try{mkdirSync(live);mkdirSync(other);writeFileSync(join(live,"source"),"one");writeFileSync(join(other,"source"),"two");const opts={state:join(root,"state"),environment:{SEMIO_LAND_CACHE:join(root,"base")},entries:["source"],readOnly:false};const own=await captureCheckoutSnapshotV1({...opts,workspace:live}),foreign=await captureCheckoutSnapshotV1({...opts,workspace:other});for(const row of rows){const presented=row.name==="foreign-presented"?foreign.root:own.root,digest=row.name==="wrong-digest"?"0".repeat(64):own.digest,oracle=db.query("select ?1 = ?2 as valid").get(row.name,"exact") as {valid:number};expect(Boolean(oracle.valid)).toBe(row.valid);const receipt=join(dirname(presented),"binding.json"),bindingDigest=createHash("sha256").update("[]").digest("hex");writeFileSync(receipt,"[]");const result=verifyHeldRuntimeCloneV1(live,presented,digest,new AbortController().signal,bindingDigest);if(row.valid){await expect(result).resolves.toBeUndefined();await expect(verifyHeldRuntimeCloneV1(live,presented,digest,new AbortController().signal,"0".repeat(64))).rejects.toThrow("Authenticated binding receipt required");}else await expect(result).rejects.toThrow();}}finally{db.close();rmSync(root,{recursive:true,force:true});}
});

test("bound launch cannot borrow another invocation or invented scope",async()=>{
 const {withHeldRuntimeBoundCloneV1}=await import("../🟦️.ts"),envelope=createScriptProcessEnvelope({version:1,owner:"test-runtime-foreign",maximumElapsedMilliseconds:0},{owner:"test-runtime-foreign"},Date.now());
 await withScriptProcessEnvelope(envelope,async invocation=>{await expect(withHeldRuntimeBoundCloneV1(invocation,{} as never,process.cwd(),process.cwd(),["repo","exec","--","test"])).rejects.toThrow("Live held runtime bootstrap required");});
});

test("a launch is a held parent only when nothing invoked it, so the overlay child of a sealed cut, which carries the cut's receipt, takes the ordinary route",()=>{
 expect(new Ajv({strict:true}).validate(dispatchSchema,dispatch)).toBe(true);
 const db=new Database(":memory:"),retained=["dev","playground","draw","react","prototype","--source-cut="+"a".repeat(64)],other=["dev","playground","draw","react","prototype"];
 try{for(const row of dispatch){
  const oracle=db.query("select case when not ?1 then 'ordinary' when ?2 then 'bound' when ?3 and not ?4 then 'parent' else 'ordinary' end as role").get(row.request,row.child,row.snapshot,row.invoked) as {role:string};
  expect({...row,role:heldRuntimePlaygroundEntryV1(row.request?retained:other,row.snapshot,row.child,row.invoked)}).toEqual(row as never);
  expect(oracle.role).toBe(row.role);
 }}finally{db.close();}
});

test("the repository script tells the rule whether it was invoked",()=>{
 const script=readFileSync(join(import.meta.dir,"../../../../../../../../../../📜️script.ts"),"utf8");
 expect(script).toContain('bootstrap.heldRuntimePlaygroundEntryV1(args,(await import("node:fs")).existsSync(new URL(".snapshot.json",import.meta.url)),false,process.env[SCRIPT_PROCESS_INVOCATION_ENV]!==undefined)==="parent"');
});
