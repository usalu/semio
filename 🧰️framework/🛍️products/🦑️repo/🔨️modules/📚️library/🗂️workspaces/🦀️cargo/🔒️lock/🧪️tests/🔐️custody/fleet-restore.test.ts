import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {tmpdir} from "node:os";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {registeredToolExecutableV1} from "../../../../../../../../../🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts";
import {ensureRepositoryCargoRegistryV1} from "../../🟦️.ts";

test("captured lock restores its own pins from the original workspace Store",async()=>{
 const root=mkdtempSync(join(tmpdir(),"captured-fleet-")),live=join(root,"live"),source=join(root,"snapshot"),store=join(root,"store"),home=join(root,"home"),lease=join(root,"lease"),manifest=join(source,"Cargo.toml"),bytes="actual captured crate",sha=createHash("sha256").update(bytes).digest("hex"),lock=`version = 4\n\n[[package]]\nname = "foo"\nversion = "1.0.0"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\nchecksum = "${sha}"\n`,saved=process.env.SEMIO_MACHINE_STATE_DIRECTORY;
 try{
  delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
  for(const path of [join(live,".cache/f"),source,join(store,"v1/fleet/fetch",sha.slice(0,2)),join(home,"registry/index/index/.cache/3/f")])mkdirSync(path,{recursive:true});
  writeFileSync(join(live,".cache/f/machine.json"),JSON.stringify({storeRoot:store}));writeFileSync(join(live,"Cargo.lock"),"unrelated live lock");writeFileSync(manifest,"[workspace]\n");writeFileSync(join(source,"Cargo.lock"),lock);writeFileSync(join(store,"v1/fleet/fetch",sha.slice(0,2),sha),bytes);writeFileSync(join(home,"registry/index/index/.cache/3/f/foo"),"index");
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"captured-registry",maximumElapsedMilliseconds:15000},{},Date.now()),async invocation=>{const control=createIssuedResourceControlV1(invocation,"captured-registry",0),env={...process.env,SEMIO_LANGUAGE:"en",CARGO_HOME:home,CARGO_NET_OFFLINE:"true",OWNER:manifest};delete env.SEMIO_FLEET_STORE_ROOT;delete env.SEMIO_FLEET_FETCH;const count=await ensureRepositoryCargoRegistryV1({workspaceRoot:source,cwd:source,program:registeredToolExecutableV1("node"),prefix:["-e","process.stdout.write(process.env.OWNER)","--"],args:["build","--manifest-path",manifest],environment:env,control,lockCustody:{leaseDirectory:lease,receiptWorkspace:live,immutable:true}});expect(count).toBe(1);});
  expect(readFileSync(join(home,"registry/cache/index.crates.io-1949cf8c6b5b557f/foo-1.0.0.crate"),"utf8")).toBe(bytes);expect(readFileSync(join(source,"Cargo.lock"),"utf8")).toBe(lock);
 }finally{if(saved===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;else process.env.SEMIO_MACHINE_STATE_DIRECTORY=saved;rmSync(root,{recursive:true,force:true});}
},30000);
