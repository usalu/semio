/** 🫀️ The sidecars `fleet-power` and `fleet-host` keep running while their lease is within the declared bound: the real scripts over a temporary store, checked against an independent Python model. */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import * as protocol from "../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🟦️.ts";
import vectors from "./🔣️.json";

const path=(name:string)=>fileURLToPath(new URL(name,import.meta.url));
const entries:Record<string,string>={power:path("../../🛰️sidecar.ts"),hosts:path("../../../📚️library/🏗️build/🚢️fleet-status/🖥️hosts/🛰️sidecar/🟦️.ts")};
const folders:string[]=[];
afterAll(()=>{for(const folder of folders)rmSync(folder,{recursive:true,force:true});});

async function verdict(role:string,row:(typeof vectors.cases)[number]):Promise<string>{
 const root=mkdtempSync(join(tmpdir(),"lease-"));folders.push(root);
 const record=join(root,"role.json"),base=join(root,"role.lease"),store=join(root,"store");
 mkdirSync(join(store,"v1","origins","g1-m01"),{recursive:true});
 const child=Bun.spawn([process.execPath,entries[role]!,"sidecar"],{stdout:"ignore",stderr:"ignore",env:{PATH:process.env.PATH??"",HOME:root,SEMIO_FLEET_STORE_ROOT:store,SEMIO_FLEET_ORIGIN:"g1-m01",SEMIO_FLEET_ROOT:root,SEMIO_FLEET_SIDECAR_RECORD:record,SEMIO_FLEET_SIDECAR_LEASE:base,...row.declaredMilliseconds===null?{}:{SEMIO_FLEET_SIDECAR_LEASE_MS:String(row.declaredMilliseconds)}}});
 protocol.writeSidecarLeaseV1(protocol.sidecarLeaseOfV1(base,child.pid),process.pid,Date.now()-row.renewedAgoMilliseconds);
 try{
  for(let waited=0;!existsSync(record)&&child.exitCode===null&&waited<60_000;waited+=100)await Bun.sleep(100);
  const left=await Promise.race([child.exited.then(()=>true),Bun.sleep(6_000).then(()=>false)]);
  if(left)expect(child.exitCode).toBe(0);
  return left?"leaves":"runs";
 }finally{child.kill();await child.exited;}
}

for(const role of vectors.roles)for(const row of vectors.cases)test(`${role}: ${row.name}`,async()=>{expect(await verdict(role,row)).toBe(row.expect);},90_000);

test("the vectors equal the independent Python model",()=>{
 const python=spawnSync("python3",["-I",path("./🐍️.py"),path("./🔣️.json"),path("../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🧬️schema/🔣️.json")],{encoding:"utf8"});
 expect(python.stderr).toBe("");
 expect(JSON.parse(python.stdout)).toEqual(vectors.cases.map(row=>row.expect));
});
