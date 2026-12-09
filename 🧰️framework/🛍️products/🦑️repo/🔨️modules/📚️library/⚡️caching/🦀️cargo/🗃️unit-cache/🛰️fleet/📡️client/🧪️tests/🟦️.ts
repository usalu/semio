/** 🧬️ Tests for the instance (namespace) that the unit cache writes to. */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fleetCacheLocalPathV1} from "../../../../../../🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts";
import {createFleetClientV1,readFleetSettingsV1} from "../🟦️.ts";

test("a leftover instance of the environment never wins over the instance the fleet facts name, the operator's override does, and no facts leave the environment and the default as they were",()=>{
 const root=realpathSync(mkdtempSync(join(realpathSync(tmpdir()),"unit-instance-")));
 try{
  const base={SEMIO_REMOTE_CACHE_ENDPOINT:"http://10.0.0.5:6094",SEMIO_REMOTE_CACHE_ACCESS:"read-write",SEMIO_UNIT_CACHE_WORKSPACE_ROOT:root};
  expect(readFleetSettingsV1(root,{...base,SEMIO_REMOTE_CACHE_INSTANCE:"semio"})!.instance,"no facts: the environment").toBe("semio");
  expect(readFleetSettingsV1(root,base)!.instance,"no facts, no instance: the policy default").toBe("main");
  const path=fleetCacheLocalPathV1(root);mkdirSync(join(path,".."),{recursive:true});
  writeFileSync(path,JSON.stringify({version:1,fetchedAtMs:Date.now(),checkedAtMs:Date.now(),selectedEndpoint:"http://10.0.0.5:6094",candidates:["http://10.0.0.5:6094"],selectedExecution:null,facts:{version:1,group:"g1",generation:1,publishedAtMs:1,publisher:{origin:"g1-server",directory:"/var/lib/semio-remote-cache",port:6094},cache:{instance:"main",access:"read-write",protocols:["bazel-http","nx-self-hosted"],protocolVersion:1},auth:{scheme:"semio-fleet-v1",roles:["cache-read","cache-write","submit","worker","admin"]}}}));
  expect(readFleetSettingsV1(root,{...base,SEMIO_REMOTE_CACHE_INSTANCE:"semio"})!.instance,"a leftover profile value loses").toBe("main");
  expect(readFleetSettingsV1(root,base)!.instance,"facts without an instance of the environment").toBe("main");
  expect(readFleetSettingsV1(root,{...base,SEMIO_REMOTE_CACHE_INSTANCE:"semio",SEMIO_REMOTE_CACHE_ENDPOINT_OVERRIDE:"1"})!.instance,"the operator's override").toBe("semio");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("uploads byte arrays and blobs",async()=>{
 const root=realpathSync(mkdtempSync(join(realpathSync(tmpdir()),"fleet-upload-"))),bodies:number[][]=[];
 try{
  const settings=readFleetSettingsV1(root,{SEMIO_REMOTE_CACHE_ENDPOINT:"https://fleet.invalid",SEMIO_REMOTE_CACHE_ACCESS:"read-write"})!;
  const client=createFleetClientV1(settings,{fetch:async (_url,init)=>{bodies.push(Array.from(new Uint8Array(await new Response(init?.body).arrayBuffer())));return new Response(null,{status:200});}});
  expect(await client.storeBlob("a".repeat(64),new Uint8Array([1,2,3]))).toBe("stored");
  expect(await client.storeBlob("b".repeat(64),new Blob([new Uint8Array([4,5])]))).toBe("stored");
  expect(bodies).toEqual([[1,2,3],[4,5]]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a state root that is not absolute turns the fleet tier off, so no `fl` state directory lands in the working directory",()=>{
 const environment={SEMIO_REMOTE_CACHE_ENDPOINT:"http://10.0.0.5:6094",SEMIO_REMOTE_CACHE_ACCESS:"read-write"};
 for(const root of ["",".","state"])expect(readFleetSettingsV1(root,environment),root).toBeUndefined();
 const absolute=realpathSync(mkdtempSync(join(realpathSync(tmpdir()),"unit-state-")));
 try{expect(readFleetSettingsV1(absolute,environment)?.stateDirectory).toBe(join(absolute,"fl"));}finally{rmSync(absolute,{recursive:true,force:true});}
});
