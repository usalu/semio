/** 🔖️ Contract: the service revision of a sealed snapshot is the digest of the content digests its receipt recorded for the service files, so snapshots that differ only outside the service code are equivalent and a missing tree never is; an independent sha256 (python) computes the same digest.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {sealedEntryOfV1} from "../../../../🏛️sealed/🟦️.ts";
import {sealedServiceRevisionV1,sealedServicesEquivalentV1} from "../🟦️.ts";
import {hostPlanAllowsFallbackV1} from "../../../../🏡️resident/🚪️client/🛰️plan/🟨️.mjs";
import cases from "./🔒️captured.json";
import rows from "./🔣️.json";

const sha=(seed:string)=>seed.repeat(64).slice(0,64).replace(/[^0-9a-f]/gu,"a"),entry="kernel/entry.ts";
const write=(store:ReturnType<typeof sealedEntryOfV1>,digest:string,files:Readonly<Record<string,string|undefined>>|null)=>{
 mkdirSync(store.directory,{recursive:true});
 writeFileSync(store.receipt(digest),JSON.stringify({version:1,entry:store.entry,digest,loader:sha("b"),createdAtMs:1,changes:{previous:null,added:0,removed:0,changed:0,paths:[]},validation:{syntaxFiles:0,syntaxMilliseconds:0,loadMilliseconds:null},tree:files===null?null:{files:Object.entries(files).flatMap(([path,seed])=>seed===undefined?[]:[[path,sha(seed),"s"]]),directories:[],listings:[],absent:[]}}));
};

for(const row of rows)test(row.name,()=>{
 const root=mkdtempSync(join(tmpdir(),"service-revision-"));
 try{
  const store=sealedEntryOfV1(root,entry),left=sha("c"),right=sha("d");
  write(store,left,row.left);write(store,right,row.right);
  const first=sealedServiceRevisionV1(root,store,left,row.paths),second=sealedServiceRevisionV1(root,store,right,row.paths);
  expect(first!==undefined&&first===second).toBe(row.equivalent);
  if(row.left!==null&&first!==undefined){
   const script="import hashlib,json,sys\nrows=json.loads(sys.argv[1]);files=json.loads(sys.argv[2]);h=hashlib.sha256()\nfor p in rows:h.update((p+'\\0'+files.get(p,'absent')+'\\0').encode())\nprint(h.hexdigest())";
   const oracle=spawnSync("python3",["-I","-c",script,JSON.stringify(row.paths),JSON.stringify(Object.fromEntries(Object.entries(row.left).map(([path,seed])=>[path,sha(seed)])))],{encoding:"utf8"});
   expect(oracle.stdout.trim()).toBe(first);
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});

/** 🪆️ Captured workers never cross seals; uncaptured plans retain the normal fallback law. */
test("captured worker seal and uncaptured fallback follow the independent fixture",async()=>{
 const script=`import json,sys,re
r=json.loads(sys.argv[1])
print(json.dumps([x["policy"] != "fresh" and re.fullmatch("[0-9a-f]{64}",x["seal"]) is None for x in r]))`;
 const oracle=spawnSync("python3",["-I","-c",script,JSON.stringify(cases)],{encoding:"utf8"});expect(oracle.status,oracle.stderr).toBe(0);const expected=JSON.parse(oracle.stdout);
 for(const [index,row] of cases.entries())expect(hostPlanAllowsFallbackV1(row.policy,{SEMIO_SEALED_DOOR_DIGEST:row.seal}),row.name).toBe(expected[index]);
 const root=mkdtempSync(join(tmpdir(),"captured-seal-"));try{const store=sealedEntryOfV1(root,entry),left=sha("c"),right=sha("d");write(store,left,{"lib/a.mjs":"11"});write(store,right,{"lib/a.mjs":"11"});expect(await sealedServicesEquivalentV1(root,entry,left,right)).toBe(false);expect(await sealedServicesEquivalentV1(root,entry,left,left)).toBe(true);expect(await sealedServicesEquivalentV1(root,entry,sha("e"),sha("e"))).toBe(false);}finally{rmSync(root,{recursive:true,force:true});}
});
