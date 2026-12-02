import {afterAll,expect,test} from "bun:test";
import {copyFileSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {carryEdgeStampsV1,staleEdgeOwnersV1} from "../../🪡️edge-heal/🟨️.mjs";
import {createComponentValidityV1,indexEnvironmentV1,readsDigestV1,recordKeysV1} from "../🟨️.mjs";

const ORACLE=fileURLToPath(new URL("./🐍️oracle/🐍️.py",import.meta.url)),scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const worlds=async(seed:number,count:number):Promise<any[]>=>{
 const directory=mkdtempSync(join(tmpdir(),"component-oracle-"));scratch.push(directory);const file=join(directory,"worlds.json"),script=join(directory,"oracle.py");copyFileSync(ORACLE,script);
 const child=Bun.spawn(["python3","-I",script,file,String(seed),String(count)],{stdout:"pipe",stderr:"pipe"}),code=await child.exited;
 expect(code).toBe(0);return JSON.parse(readFileSync(file,"utf8"));
};
const closed=(reads:any)=>{const out:any={};for(const key of["owners","paths","packages","modules","workspaces"])if(reads[key].length)out[key]=reads[key];if(reads.lock)out.lock=true;return out;};

test("the component rule equals the CPython oracle on random worlds: keys, digests of the components an owner read, the owners an environment change re-stales; and it misses no owner whose edges truly changed",async()=>{
 let records=0,stale=0,truth=0;
 for(const world of await worlds(1127,60)){
  const first=createComponentValidityV1(world.env1),second=createComponentValidityV1(world.env2),index1=indexEnvironmentV1(world.env1),flagged:string[]=[];
  for(const record of world.records){
   const row1=world.env1.owners.find((owner:string[])=>owner[0]===record.name),row={root:row1[1],nativeRoot:row1[2],reads:closed(record.reads)};
   expect(recordKeysV1({name:record.name,...row},row.reads,index1)).toEqual(record.keys);
   expect(readsDigestV1(record.keys,index1)).toBe(record.readsDigest);
   expect(first.digestOf(record.name,row)).toBe(record.readsDigest);expect(first.holds(record.name,{...row,edgesReads:record.readsDigest})).toBe(true);
   if(!second.holds(record.name,{...row,edgesReads:record.readsDigest}))flagged.push(record.name);
  }
  expect(flagged.sort()).toEqual(world.flagged);
  for(const name of world.truth)expect(flagged.includes(name),`${name} changed but was not re-staled`).toBe(true);
  records+=world.records.length;stale+=flagged.length;truth+=world.truth.length;
 }
 expect(records).toBeGreaterThan(1000);expect(stale).toBeLessThan(records);expect(stale).toBeGreaterThanOrEqual(truth);
});

test("an environment change re-stales only the owners whose components changed: the others still hold, however many environments lie between",async()=>{
 const [world]=await worlds(7,1),second=createComponentValidityV1(world.env2),first=createComponentValidityV1(world.env1),owners:Record<string,any>={};
 for(const record of world.records){const row1=world.env1.owners.find((owner:string[])=>owner[0]===record.name);owners[record.name]={root:row1[1],nativeRoot:row1[2]??undefined,reads:closed(record.reads),edgesReads:first.digestOf(record.name,{root:row1[1],nativeRoot:row1[2],reads:closed(record.reads)}),kind:"project"};}
 const tagged=world.records[0].name,names=world.records.map((record:any)=>record.name);owners[tagged].tag="tests";
 const stale=staleEdgeOwnersV1(owners,second.holds);
 expect(stale.edges).toEqual(names.filter((name:string)=>name!==tagged&&world.flagged.includes(name)).sort());
 expect(stale.tagged).toEqual(world.flagged.includes(tagged)?[tagged]:[]);
 const bare=names[1],unstamped={...owners[bare],edgesReads:undefined};
 expect(staleEdgeOwnersV1({[bare]:unstamped},second.holds).edges,"an owner without a recorded digest is always stale").toEqual([bare]);
 expect(staleEdgeOwnersV1({[bare]:unstamped},second.holds,[bare]).edges,"an owner pending for inference is left to its wave").toEqual([]);
});

test("a build stamps carried owners with the digest of the components they read and leaves every other row as it is",async()=>{
 const [world]=await worlds(11,1),judge=createComponentValidityV1(world.env2),record=world.records[0],row1=world.env1.owners.find((owner:string[])=>owner[0]===record.name);
 const owners:Record<string,any>={[record.name]:{root:row1[1],nativeRoot:row1[2]??undefined,reads:closed(record.reads),kind:"project"},other:{root:"o",kind:"project"}};
 carryEdgeStampsV1({owners,carried:[record.name,"other"],returned:new Set(["other"]),component:judge});
 expect(owners[record.name].edgesReads).toBe(judge.digestOf(record.name,owners[record.name]));expect(owners[record.name].edgesReads).toBeDefined();expect(owners.other).toEqual({root:"o",kind:"project"});
});
