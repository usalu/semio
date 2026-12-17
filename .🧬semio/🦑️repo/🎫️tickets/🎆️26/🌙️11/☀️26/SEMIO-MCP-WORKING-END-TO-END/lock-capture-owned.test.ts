import {test,expect} from "bun:test";
import {mkdtempSync,writeFileSync,rmSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {ensureRepositoryCargoLockV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🔒️lock/🟦️.ts";
import {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope} from "@semio-tech/process/routing";
test("real repository lock owner elides path-only cargo metadata",async()=>{
 const area=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!area)throw Error("Ticket artifacts required");const root=mkdtempSync(join(area,"lc-")),lock=join(root,"Cargo.lock"),manifest=join(root,"Cargo.toml");
 try{writeFileSync(manifest,"[workspace]\n");writeFileSync(lock,'version = 4\n\n[[package]]\nname = "a"\nversion = "0.1.0"\n');await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:lock-owner",maximumElapsedMilliseconds:30000},{},Date.now()),async original=>{const control=createIssuedResourceControlV1(original,"test:lock-owner",30000);expect(await ensureRepositoryCargoLockV1({workspaceRoot:root,cwd:root,program:process.execPath,prefix:[join(import.meta.dir,"lock-capture-owned-child.mjs")],args:["build","--manifest-path",manifest],environment:{...process.env,CARGO_NET_OFFLINE:"true",SEMIO_LANGUAGE:"en"},control,force:true,lockCustody:{leaseDirectory:join(root,"leases"),receiptWorkspace:root,immutable:false}})).toBe("refreshed");expect(readFileSync(lock,"utf8")).toContain('name = "b"');});}finally{rmSync(root,{recursive:true,force:true});}
},30000);
