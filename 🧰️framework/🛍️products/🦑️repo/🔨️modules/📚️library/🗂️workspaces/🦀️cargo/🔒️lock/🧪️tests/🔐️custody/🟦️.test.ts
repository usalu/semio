import {afterAll,test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {Database} from "bun:sqlite";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {repositoryCachePartitionRootV1} from "../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import {ensureCargoLockCurrentV1} from "../../../../../../../../../🔨️modules/🏃️process/🦀️cargo-workspace/🟦️.ts";
import {registeredToolExecutableV1} from "../../../../../../../../../🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts";
import "../../🟦️.ts";
import fixture from "./🔣️.json";
import {setAsideMachineStateV1} from "../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🚧️fence/🟦️.ts";
import {requireOwnTestStateV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🏖️sandbox/🛑️stray/🟦️.ts";

const node=registeredToolExecutableV1("node"),cargo=registeredToolExecutableV1("cargo");
const restore=setAsideMachineStateV1();
afterAll(restore);
requireOwnTestStateV1(process.env.SEMIO_TEST_ARTIFACT_DIR??".");

test("registered Cargo lock adapter keeps source and machine custody separate",async()=>{
 const base=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!base)throw Error("Ticket output required");const root=mkdtempSync(join(resolve(base),"k"));
 try{for(const row of fixture.cases){const dir=join(root,row.id),owner=join(dir,"o"),source=row.cut?join(owner,"cut"):owner,lease=join(dir,"l"),manifest=join(source,"Cargo.toml"),lock=join(source,"Cargo.lock"),trace=join(dir,"calls");mkdirSync(source,{recursive:true});mkdirSync(repositoryCachePartitionRootV1(owner,"rust"),{recursive:true});writeFileSync(manifest,'[package]\nname="fixture"\nversion="0.1.0"\n');const before='version = 4\n\n[[package]]\nname = "fixture"\nversion = "0.1.0"\n';writeFileSync(lock,before);
 const script='const f=require("node:fs"),a=process.argv.slice(1),m=process.env.MANIFEST;f.appendFileSync(process.env.TRACE,JSON.stringify(a)+"\\n");if(a[0]==="locate-project")console.log(m);else if(a[0]==="metadata")console.log(JSON.stringify({packages:[{manifest_path:m}]}));else if(a[0]==="update"&&process.env.STALE==="yes"){console.error("error: cannot update the lock file because --locked was passed");process.exit(1)}';
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"lock-fixture",maximumElapsedMilliseconds:10000},{},Date.now()),async invocation=>{const control=createIssuedResourceControlV1(invocation,"lock-fixture",0),request={workspaceRoot:source,cwd:source,program:node,prefix:["-e",script,"--"],args:["build","--manifest-path",manifest],environment:{...process.env,SEMIO_LANGUAGE:"en",MANIFEST:manifest,TRACE:trace,STALE:row.stale?"yes":"no"},control,force:true,lockCustody:{leaseDirectory:lease,receiptWorkspace:owner,immutable:row.cut}};const accepted=await ensureCargoLockCurrentV1(request).then(()=>true,()=>false);expect(accepted,row.id).toBe(!row.stale);});
 expect(readFileSync(lock,"utf8"),row.id).toBe(before);const receipt=join(repositoryCachePartitionRootV1(owner,"rust"),"cargo/lock");if(!row.stale){const names=readdirSync(receipt);expect(names.length,row.id).toBe(1);const data=JSON.parse(readFileSync(join(receipt,names[0]!),"utf8"));expect(data.lock.path).toBe(lock);}if(row.cut)expect(existsSync(join(source,".cache")),row.id).toBe(false);const dbpath=join(lease,createHash("sha256").update("cargo-lock:"+source).digest("hex")+".sqlite");expect(existsSync(dbpath),row.id).toBe(true);const db=new Database(dbpath,{readonly:true});expect(db.query("pragma integrity_check").values()[0]![0]).toBe("ok");db.close();const calls=readFileSync(trace,"utf8").trim().split("\n").map(line=>JSON.parse(line) as string[]);if(row.cut)expect(calls.filter(args=>args[0]==="update"||args[0]==="metadata").every(args=>args.includes("--locked"))).toBe(true);}
 const owner=join(root,"real"),source=join(owner,"cut"),manifest=join(source,"Cargo.toml"),lock=join(source,"Cargo.lock"),lease=join(root,"real-lease");mkdirSync(join(source,"src"),{recursive:true});writeFileSync(join(source,"src/lib.rs"),"pub fn a() {}\n");writeFileSync(manifest,'[workspace]\n[package]\nname="fixture"\nversion="0.1.0"\nedition="2021"\n');const before='version = 4\n\n[[package]]\nname = "fixture"\nversion = "0.1.0"\n';writeFileSync(lock,before);
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"actual-lock",maximumElapsedMilliseconds:15000},{},Date.now()),async invocation=>{const control=createIssuedResourceControlV1(invocation,"actual-lock",0),request={workspaceRoot:source,cwd:source,program:cargo,prefix:[],args:["build","--manifest-path",manifest],environment:{...process.env,SEMIO_LANGUAGE:"en",CARGO_NET_OFFLINE:"true"},control,force:true,lockCustody:{leaseDirectory:lease,receiptWorkspace:owner,immutable:true}};expect(await ensureCargoLockCurrentV1(request)).toBe("current");writeFileSync(manifest,'[workspace]\n[package]\nname="fixture"\nversion="0.2.0"\nedition="2021"\n');await expect(ensureCargoLockCurrentV1(request)).rejects.toThrow();expect(readFileSync(lock,"utf8")).toBe(before);expect(existsSync(join(source,".cache"))).toBe(false);});
 }finally{rmSync(root,{recursive:true,force:true});}
},30000);

(process.platform === "win32" ? test.skip : test)("the registered adapter preserves an actual child termination signal",async()=>{
 const base=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!base)throw Error("Ticket output required");const root=mkdtempSync(join(resolve(base),"signal-")),manifest=join(root,"Cargo.toml");
 try{writeFileSync(manifest,"[workspace]\n");await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"lock-signal",maximumElapsedMilliseconds:10000},{},Date.now()),async invocation=>{const control=createIssuedResourceControlV1(invocation,"lock-signal",0),request={workspaceRoot:root,cwd:root,program:node,prefix:["-e","process.kill(process.pid, \"SIGTERM\")","--"],args:["build","--manifest-path",manifest],environment:{...process.env,SEMIO_LANGUAGE:"en"},control,force:true,lockCustody:{leaseDirectory:join(root,"leases"),receiptWorkspace:root,immutable:false}};const failure=await ensureCargoLockCurrentV1(request).then(()=>null,error=>error);expect(failure?.diagnostic?.status).toBeNull();expect(failure?.diagnostic?.signal).toBe("SIGTERM");expect(failure?.message).toContain("SIGTERM");});}finally{rmSync(root,{recursive:true,force:true});}
},15000);
