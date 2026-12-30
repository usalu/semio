/** 🔒️ Contract: before a remote `cargo build` is pinned the requester brings the workspace `Cargo.lock` up to date with the live tree through the path-only refresh, so a path crate that appeared since the lock was written never makes a worker fail `--locked`; operations and arguments without a checkout workspace are left alone, a lock that cannot be made current refuses the request, and the default step runs the launcher (never the raw compiler ingress).
 * @see ../../📌️pins/🔒️lock/🟦️.ts */
import{mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{createHash}from"node:crypto";
import Ajv from "ajv";
import{Database}from"bun:sqlite";
import{remoteRunArgumentsV1}from"../../⌨️command/🟦️.ts";
import{remoteOperationTableV1,resolveRemoteOperationV1}from"../../📐️policy/🟦️.ts";
import workerCases from "./worker-verification.json" with {type:"json"};
import buildRoute from "../../../../../⌨️command/🦀️cargo/📥️request/🧬️schema/build-route.json" with {type:"json"};
import table from "./🔣️.json" with {type:"json"};
import diagnostics from "./diagnostic.json" with {type:"json"};
import{repositoryCachePartitionRootV1}from"../../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import{cargoLockReceiptPathV1}from"../../../../../../../../../../🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🟦️.ts";
import{isolatedCargoInspectionArgumentsV1}from"../../../../../🌡️host-capacity/🔍️cargo-inspection/🟦️.ts";
import{afterAll,expect,test}from"bun:test";
import{remoteLockEnsureWithV1,remoteWorkerVerifiedLockPinsCurrentV1,remoteWorkerVerifiedLockPinsV1,remoteWorkspaceLockCurrentV1}from"../../📌️pins/🔒️lock/🟦️.ts";
import{rustPartitionPlacementV1}from"../../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/📍️placement.ts";
import{setAsideMachineStateV1}from"../../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🚧️fence/🟦️.ts";
import{requireOwnTestStateV1}from"../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🏖️sandbox/🛑️stray/🟦️.ts";

const restore=setAsideMachineStateV1();
afterAll(restore);
requireOwnTestStateV1(tmpdir(),[rustPartitionPlacementV1()]);
const signal=new AbortController().signal;

const rows:readonly Readonly<{name:string;receipt:string;results:readonly Readonly<{status:number|null;stderr?:string;write?:boolean}>[];expected:string;routes:string[]}>[]=table;

test("only a declared operation with a checkout workspace asks the ensure step, with the manifest of that workspace and the offline grant",async()=>{
 const calls:{manifest:string;environment:Record<string,string|undefined>}[]=[];
 const ensure=async(input:{manifest:string;environment:Record<string,string|undefined>})=>{calls.push(input);return"refreshed" as const;};
 expect(await remoteWorkspaceLockCurrentV1("/c","cargo build",{workspace:["ws/leaf/"]},{A:"1"},signal,ensure as never)).toEqual({kind:"refreshed"});
 expect(calls[0]!.manifest).toBe("ws/leaf/Cargo.toml");expect(calls.length).toBe(1);
 for(const [operation,args] of [["cargo check",{workspace:["ws"]}],["run",{task:["x"]}],["cargo build",{}],["cargo build",{workspace:["../out"]}],["cargo build",{workspace:["a","b"]}]] as const)expect(await remoteWorkspaceLockCurrentV1("/c",operation,args,{},signal,ensure as never)).toEqual({kind:"none"});
 expect(calls.length).toBe(1);
 expect(await remoteWorkspaceLockCurrentV1("/c","cargo build",{workspace:["ws"]},{},signal,(async()=>"current") as never)).toEqual({kind:"current"});
});

test("a lock that cannot be made current is refused with the reason in both languages, an abort is not swallowed",async()=>{
 const refusal=Object.assign(Error("no"),{texts:{en:"would change a registry package",de:"würde ein Registry-Paket ändern"}});
 const refused=await remoteWorkspaceLockCurrentV1("/c","cargo build",{workspace:["ws"]},{},signal,(async()=>{throw refusal;}) as never);
 expect(refused.kind).toBe("refused");expect((refused as {detail:string}).detail).toContain("registry");expect((refused as {detail:string}).detail).toContain("Registry");
 expect((await remoteWorkspaceLockCurrentV1("/c","cargo build",{workspace:["ws"]},{},signal,(async()=>{throw Error("boom");}) as never)).kind).toBe("refused");
 const stop=new AbortController();stop.abort(new Error("stop"));
 await expect(remoteWorkspaceLockCurrentV1("/c","cargo build",{workspace:["ws"]},{},stop.signal,(async()=>{throw Error("boom");}) as never)).rejects.toThrow("stop");
});

test("the portable cases agree with the receipt and refresh decision in SQLite", async()=>{
 const step={type:"object",additionalProperties:false,required:["status"],properties:{status:{type:["integer","null"]},stderr:{type:"string"},write:{type:"boolean"}}};
 const schema={type:"array",minItems:1,items:{type:"object",additionalProperties:false,required:["name","receipt","results","expected","routes"],properties:{name:{type:"string"},receipt:{enum:["current","stale","incomplete","absent"]},results:{type:"array",minItems:1,maxItems:3,items:step},expected:{enum:["current","refreshed","refused"]},routes:{type:"array",items:{enum:["inspect","verify","refresh"]}}}}};
 expect(new Ajv({strict:true,allowUnionTypes:true}).compile(schema)(rows)).toBe(true);
 const sql=new Database(":memory:");
 const independent=sql.query(`SELECT CASE
  WHEN ?1 IS NOT 0 THEN 'refused'
  WHEN ?2 = 'current' OR ?3 IS 0 THEN 'current'
  WHEN ?3 IS NOT NULL AND ?4 LIKE '%lock file %needs to be updated%--locked%' AND ?5 IS 0
    THEN CASE WHEN ?6 THEN 'refreshed' ELSE 'current' END
  ELSE 'refused' END AS outcome`);
 for(const row of rows){
  const [inspect, verify, refresh]=row.results;
  expect(independent.get(inspect!.status,row.receipt,verify?.status??null,verify?.stderr??"",refresh?.status??null,Number(refresh?.write??false))).toEqual({outcome:row.expected});
 }
 sql.close();
});

for(const row of rows)test(row.name, async()=>{
 const root=mkdtempSync(join(tmpdir(),"lock-"));
 try{
  const workspace=join(root,"ws"),owner=join(workspace,"Cargo.toml"),member=join(workspace,"member","Cargo.toml"),lock=join(workspace,"Cargo.lock");
  mkdirSync(join(workspace,"member"),{recursive:true});
  writeFileSync(owner,"[workspace]\n");writeFileSync(member,"[package]\n");writeFileSync(lock,"version = 4\n");
  const sha=(path:string)=>createHash("sha256").update(readFileSync(path)).digest("hex");
  if(row.receipt!=="absent"){
   const directory=join(repositoryCachePartitionRootV1(root,"rust"),"cargo/lock");mkdirSync(directory,{recursive:true});
   writeFileSync(cargoLockReceiptPathV1(directory,root,owner),JSON.stringify({version:1,lock:{path:lock,sha256:row.receipt==="stale"?"0".repeat(64):sha(lock)},manifests:(row.receipt==="incomplete"?[owner]:[owner,member]).map(path=>({path,sha256:sha(path)}))}));
  }
  const calls:string[]=[];
  const ensure=remoteLockEnsureWithV1(async(program,args,input)=>{
   const index=calls.length,route=args.includes("--locked")?(args.includes("--no-deps")?"inspect":"verify"):"refresh";
   expect(program).toBe("/bin/repo");expect(args.slice(0,4)).toEqual(["cargo",route==="inspect"?"--store=isolated":"--store=shared","--configuration=prototype","--"]);
   expect(args).toContain("--offline");expect(args[args.indexOf("--manifest-path")+1]).toBe(route==="inspect"?"ws/member/Cargo.toml":member);
   expect(input.cwd).toBe(root);expect(input.environment.CARGO_NET_OFFLINE).toBe("true");
   expect(isolatedCargoInspectionArgumentsV1(args,input.environment)).toBe(route==="inspect");
   calls.push(route);
   const result=row.results[index]!;
   expect(result).toBeDefined();
   if(result.write)writeFileSync(lock,"version = 4\n[[package]]\nname = \"member\"\n");
   return {status:result.status,stderr:result.stderr??"",stdout:index===0?JSON.stringify({workspace_root:workspace,packages:[{manifest_path:member}]}):""};
  });
  const result=await remoteWorkspaceLockCurrentV1(root,"cargo build",{workspace:["ws/member"]},{SEMIO_REPO_BINARY:"/bin/repo"},signal,ensure);
  expect<string>(result.kind).toBe(row.expected);
  expect(calls).toEqual(row.routes);
 }finally{rmSync(root,{recursive:true,force:true});}
});


test("a manifest outside the checkout is rejected before inspection",async()=>{
 let called=false;
 const ensure=remoteLockEnsureWithV1(async()=>{called=true;return{status:0,stdout:"",stderr:""};});
 await expect(ensure({root:"/checkout",manifest:"../outside/Cargo.toml",environment:{},signal})).rejects.toThrow("outside the checkout");
 expect(called).toBe(false);
});

test("explicit worker verification is a requester setting and the native operation stays locked",()=>{
 const schema={type:"array",minItems:1,items:{type:"object",additionalProperties:false,required:["name","operation","flags","result"],properties:{name:{type:"string"},operation:{type:"string"},flags:{type:"array",items:{type:"string"}},result:{enum:["default","worker","refused"]}}}};
 expect(new Ajv({strict:true}).compile(schema)(workerCases)).toBe(true);
 expect(buildRoute.const.cargo).toEqual(["build","--locked"]);
 const sql=new Database(":memory:"),decision=sql.query(`SELECT CASE
  WHEN json_array_length(?2)=0 THEN 'default'
  WHEN ?1='cargo build' AND json_array_length(?2)=1 AND json_extract(?2,'$[0]')='--worker-verify-lock' THEN 'worker'
  ELSE 'refused' END AS result`);
 try{
  const table=remoteOperationTableV1();
  for(const row of workerCases){
   expect(decision.get(row.operation,JSON.stringify(row.flags))).toEqual({result:row.result});
   const parse=()=>remoteRunArgumentsV1(["run","--on","any",...row.operation.split(" "),...row.flags,"ws"]);
   if(row.result==="refused"){expect(parse).toThrow();continue;}
   const parsed=parse();
   expect(parsed.workerVerifyLock).toBe(row.result==="worker"?true:undefined);
   expect(parsed.arguments).toEqual({workspace:["ws"]});
   const resolved=resolveRemoteOperationV1(table,parsed.id,parsed.arguments);
   expect(resolved.ok).toBe(true);
   if(resolved.ok)expect(resolved.argv).not.toContain("--worker-verify-lock");
  }
 }finally{sql.close();}
});

test("worker verification only reads established nested workspace pins and refuses missing or changed bytes",async()=>{
 const root=mkdtempSync(join(tmpdir(),"remote-worker-lock-"));
 try{
  const ws=join(root,"ws"),leaf=join(ws,"leaf"),manifest=join(leaf,"Cargo.toml"),owner=join(ws,"Cargo.toml"),lock=join(ws,"Cargo.lock");
  mkdirSync(leaf,{recursive:true});
  writeFileSync(manifest,"member-manifest");writeFileSync(owner,"owner-manifest");writeFileSync(join(leaf,"Cargo.lock"),"unrelated");
  const calls:string[][]=[],probe=async(_program:string,words:readonly string[])=>{
   calls.push([...words]);return{status:0,stdout:JSON.stringify({workspace_root:ws,packages:[{manifest_path:manifest}]}),stderr:""};
  };
  const pins=()=>remoteWorkerVerifiedLockPinsV1(root,"cargo build",{workspace:["ws/leaf"]},{},signal,probe);
  await expect(pins()).rejects.toThrow("Cargo.lock");
  writeFileSync(lock,"lock-original");
  const accepted=await pins();
  expect(accepted.map(pin=>pin.path)).toEqual(["ws/leaf/Cargo.toml","ws/Cargo.toml","ws/Cargo.lock"]);
  expect(accepted[2]!.sha256).toBe(createHash("sha256").update("lock-original").digest("hex"));
  expect(calls.map(words=>words.slice(-2))).toEqual([["--locked","--no-deps"],["--locked","--no-deps"]]);
  remoteWorkerVerifiedLockPinsCurrentV1(root,accepted);
  writeFileSync(lock,"lock-altered");
  expect(()=>remoteWorkerVerifiedLockPinsCurrentV1(root,accepted)).toThrow("Cargo input changed: ws/Cargo.lock");
  rmSync(lock);
  expect(()=>remoteWorkerVerifiedLockPinsCurrentV1(root,accepted)).toThrow("Cargo.lock");
  await expect(remoteWorkerVerifiedLockPinsV1(root,"cargo check",{workspace:["ws/leaf"]},{},signal,probe)).rejects.toThrow("exact cargo build");
  expect(calls).toHaveLength(2);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("offline refusal retains first error and bounded tail",async()=>{
 const schema={type:"array",minItems:1,items:{type:"object",additionalProperties:false,required:["stderr","error","tail"],properties:{stderr:{type:"string"},error:{type:"string"},tail:{type:"string"}}}};
 expect(new Ajv({strict:true}).compile(schema)(diagnostics)).toBe(true);
 const sql=new Database(":memory:");
 try{for(const row of diagnostics){
  const ensure=remoteLockEnsureWithV1(async()=>({status:101,stderr:row.stderr,stdout:""}));
  const result=await remoteWorkspaceLockCurrentV1("/c","cargo build",{workspace:["ws"]},{},signal,ensure);
  expect(result.kind).toBe("refused");
  if(result.kind==="refused"){expect(sql.query("SELECT instr(?1, ?2)>0 AND instr(?1, ?3)>0 AND length(?1)<=500 AS ok").get(result.detail,row.error,row.tail)).toEqual({ok:1});}
 }}finally{sql.close();}
});
