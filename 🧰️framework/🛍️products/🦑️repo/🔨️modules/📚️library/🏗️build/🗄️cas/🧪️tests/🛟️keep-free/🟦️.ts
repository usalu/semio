/** 🪣️ Contract: the room a role keeps free moves the limit of its store and nothing else. The reserve, the used shares that start the reclaim, the bytes a reclaim has to free and the cap above which a write is refused are those of the same policy without the value; a role without one is judged as before. A Python model computes the same figures.
 * @see ./🔣️.json */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {casEffectiveCapBytesV1,casKeepFreeBytesV1,casPartitionNeedBytesV1,casPartitionPolicyForV1,casRefusalCapBytesV1,casReserveBytesV1,type CasPartitionV1} from "../../🌡️partition/🟦️.ts";
import {CasCapRefusalV1,createCasGuardV1,resetCasGuardsV1} from "../../🚦️guard/🟦️.ts";
import {casUsageHintPathV1,writeCasCensusV1,type CasCensusV1} from "../../🧹️collector/🟦️.ts";
import {remoteCacheBlobBoundV1} from "../../../🌐️remote-cache/🖥️server/🟦️.ts";
import remote from "../../../🔣️policy.json" with {type:"json"};
import {CAS_POLICY_V1,type CasPolicyV1,type CasRoleV1} from "../../🧬️schema/🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const without:CasPolicyV1={...CAS_POLICY_V1,sizing:{...CAS_POLICY_V1.sizing,roles:CAS_POLICY_V1.sizing.roles.map(({keepFreeBytes:_,...role})=>role)}};
const keeping:CasPolicyV1={...CAS_POLICY_V1,sizing:{...CAS_POLICY_V1.sizing,roles:CAS_POLICY_V1.sizing.roles.map(role=>role.id==="cache-host"?{...role,keepFreeBytes:40_000_000_000}:role)}};
const partitionOf=(row:(typeof vectors.rows)[number]):CasPartitionV1=>({partition:"/v",totalBytes:row.total,freeBytes:row.free,role:row.role as CasRoleV1});

test("only the cache host keeps room free, and the independent model agrees with every frozen figure",()=>{
 expect(CAS_POLICY_V1.sizing.roles.map(role=>[role.id,role.keepFreeBytes??null])).toEqual([["worker",null],["builder",null],["cache-host",30_064_771_072]]);
 expect<unknown>(vectors.sizing).toEqual(CAS_POLICY_V1.sizing);
 const model=spawnSync(testPythonV1()??"python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(vectors),encoding:"utf8"});
 expect(model.status,model.stderr).toBe(0);
 expect(JSON.parse(model.stdout)).toEqual(vectors.rows.map(row=>row.expected));
});

test("the limit leaves the room free; the reserve, the reclaim and the refusal are those without the value",()=>{
 for(const row of vectors.rows){
  const partition=partitionOf(row),store=row.store??undefined;
  expect({limit:casEffectiveCapBytesV1(CAS_POLICY_V1,partition,store),refusal:casRefusalCapBytesV1(CAS_POLICY_V1,partition,store),reserve:casReserveBytesV1(CAS_POLICY_V1,partition),keep:casKeepFreeBytesV1(CAS_POLICY_V1,partition)},row.name).toEqual(row.expected);
  expect(casRefusalCapBytesV1(CAS_POLICY_V1,partition,store),row.name).toBe(casEffectiveCapBytesV1(without,partition,store));
  expect(casReserveBytesV1(CAS_POLICY_V1,partition),row.name).toBe(casReserveBytesV1(without,partition));
  const judged=casPartitionPolicyForV1(CAS_POLICY_V1,partition,store),before=casPartitionPolicyForV1(without,partition,store);
  expect(judged.partition,row.name).toEqual(before.partition);
  expect(casPartitionNeedBytesV1(partition,judged),row.name).toBe(casPartitionNeedBytesV1(partition,before));
  if(row.role!=="cache-host")expect(judged.capBytes,row.name).toBe(before.capBytes);
 }
});

const scratch:string[]=[];
afterAll(()=>{for(const root of scratch)rmSync(root,{recursive:true,force:true});});

test("a cache server over its limit but below the refusal cap collects and stores; above the refusal cap it refuses, as without the value",async()=>{
 const GiB=2**30,MiB=2**20,totalBytes=926*GiB;
 for(const[name,used,free,refused]of[["over the limit only",31,37,false],["over the refusal cap",45,37,true]] as const)for(const[variant,policy]of[["with",keeping],["without",without]] as const){
  resetCasGuardsV1();
  const base=process.env.SEMIO_TEST_ARTIFACT_DIR||tmpdir();mkdirSync(base,{recursive:true});const root=realpathSync(mkdtempSync(join(base,"keep-free-")));scratch.push(root);
  mkdirSync(join(root,"v1"),{recursive:true});writeFileSync(casUsageHintPathV1(root),JSON.stringify({version:1,bytes:used*GiB,atMs:Date.now()}));
  let collections=0;
  const partition:CasPartitionV1={partition:"/v",totalBytes,freeBytes:free*GiB,role:"cache-host"};
  const guard=createCasGuardV1({root,policy:{...policy,capBytes:40*GiB,minAgeMs:0,admissionBudgetMs:250},refuseOverCap:true,partition:()=>partition,usage:async()=>used*GiB,collect:async()=>{collections++;return{status:"collected",freedBytes:0} as never;}});
  const outcome=await guard.admit(MiB).then(()=>"stored",(error:unknown)=>error instanceof CasCapRefusalV1?"refused":String(error));
  expect(outcome,name+" "+variant).toBe(refused?"refused":"stored");
  await guard.settle();
  if(variant==="with")expect(collections,name).toBeGreaterThan(0);
 }
},60_000);

test("the server's blob bound follows the limit: of the bytes its live index pins it lets go what no longer fits, which without the value it keeps",async()=>{
 const GiB=2**30,hub=vectors.rows[0]!,{blobSharePercent,blobRoom}=remote.remoteCache.server,pinned=Math.round(38.8*GiB),rest=hub.store!-pinned,empty={objects:0,bytes:0};
 const base=process.env.SEMIO_TEST_ARTIFACT_DIR||tmpdir();mkdirSync(base,{recursive:true});const root=realpathSync(mkdtempSync(join(base,"keep-free-server-")));scratch.push(root);
 mkdirSync(join(root,"v1"),{recursive:true});writeFileSync(casUsageHintPathV1(root),JSON.stringify({version:1,bytes:hub.store,atMs:Date.now()}));
 const model="import json,sys\nr=json.load(sys.stdin)\ncap=r['cap'];share=min(cap,max(cap*r['share']//100,r['need']));head=max(cap*r['headroom']//100,r['young'])\nprint(min(share,max(cap*r['floor']//100,cap-r['held']-head)))";
 for(const[split,held,young,letsGo]of[["the rest is in flight or unreferenced",0,rest,[2,3]],["the rest is held by unit caches",rest,0,[10,11]]] as const){
  const census:CasCensusV1={version:1,atMs:Date.now(),objects:1,bytes:hub.store!,classes:{pinned:{objects:1,bytes:pinned},held:{objects:1,bytes:held},leased:empty,linked:empty,expired:empty,young:{objects:1,bytes:young},unreferenced:empty},holders:[{kind:"pin",holder:"remote-cache-live-1",label:"remote-cache-live-1",entries:0,objects:1,bytes:pinned}]};
  await writeCasCensusV1(root,census);
  const bounds:number[]=[];
  for(const[policy,cap]of[[keeping,48*GiB],[without,hub.expected.refusal]] as const){
   const bound=(await remoteCacheBlobBoundV1({root,policy},blobSharePercent,()=>partitionOf(hub),blobRoom,pinned))!;
   const answer=spawnSync(testPythonV1()??"python3",["-I","-c",model],{input:JSON.stringify({cap,share:blobSharePercent,need:pinned,held,young,headroom:blobRoom.headroomPercent,floor:blobRoom.floorPercent}),encoding:"utf8"});
   expect(Number(answer.stdout),answer.stderr).toBe(bound);
   bounds.push(bound);
  }
  const[kept,before]=bounds as [number,number],released=(pinned-kept)/GiB;
  expect(released,split).toBeGreaterThan(letsGo[0]);expect(released,split).toBeLessThan(letsGo[1]);
  expect(before,split).toBeGreaterThan(kept);
  console.log(split+": lets go "+released.toFixed(2)+" GiB, without the value "+(Math.max(0,pinned-before)/GiB).toFixed(2)+" GiB");
 }
});
