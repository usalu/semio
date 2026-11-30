import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {casReserveBytesV1,type CasPartitionV1} from "../../🌡️partition/🟦️.ts";
import {CAS_POLICY_V1} from "../../🧬️schema/🟦️.ts";
import {CasCapRefusalV1,createCasGuardV1} from "../🟦️.ts";

const GiB=2**30,directories:string[]=[];
afterAll(()=>{for(const directory of directories)rmSync(directory,{recursive:true,force:true});});
const total=926*GiB,reserve=casReserveBytesV1(CAS_POLICY_V1,{totalBytes:total,role:"cache-host"}),partitionAt=(free:number):CasPartitionV1=>({partition:"/volume",totalBytes:total,freeBytes:free,role:"cache-host"});
const classes=(unreferenced:number)=>Object.fromEntries(["pinned","held","leased","linked","expired","young","unreferenced"].map(kind=>[kind,{objects:kind==="unreferenced"&&unreferenced>0?1:0,bytes:kind==="unreferenced"?unreferenced:0}]));
function store(unreferenced:number){
 const root=mkdtempSync(join(tmpdir(),"cas-guard-evict-"));directories.push(root);mkdirSync(join(root,"v1"),{recursive:true});
 const at=Date.now();
 writeFileSync(join(root,"v1","census.json"),JSON.stringify({version:1,atMs:at-3_600_000,objects:2,bytes:48*GiB,classes:classes(unreferenced),holders:[]}));
 writeFileSync(join(root,"v1","usage.json"),JSON.stringify({version:1,bytes:48*GiB,atMs:at}));
 return root;
}
const guardOf=(root:string,free:number,lines:string[])=>createCasGuardV1({root,refuseOverCap:true,partition:()=>partitionAt(free),usage:async()=>48*GiB,evicting:line=>lines.push(line)});

test("the incident: the partition sits just below its reserve, the census names 38 GiB nobody references, so the write is admitted and the collection starts instead of a 507, told once in both languages",async()=>{
 const lines:string[]=[],guard=guardOf(store(38*GiB),reserve-2**30,lines);
 const verdict=await guard.admit(2**20);
 expect(verdict.action).toBe("collect-background");
 expect(lines).toHaveLength(1);
 expect(lines[0]).toContain("this write is admitted and the 38 GiB nobody references are collected now");
 expect(verdict.reason).toBe("cap-exceeded");
 expect(lines[0]).toContain("dieses Schreiben wird zugelassen und die 38 GiB, auf die niemand verweist, werden jetzt gesammelt");
});

test("when nothing collectable covers the shortfall the write is still refused with the typed refusal",async()=>{
 const guard=guardOf(store(0),reserve-2**30,[]);
 await expect(guard.admit(2**20)).rejects.toBeInstanceOf(CasCapRefusalV1);
});

test("below half the reserve the write is refused whatever the census says: the hard floor holds",async()=>{
 const guard=guardOf(store(38*GiB),Math.floor(reserve*0.4),[]);
 await expect(guard.admit(2**20)).rejects.toBeInstanceOf(CasCapRefusalV1);
});

test("a census older than the believed age promises nothing: the write is refused as before",async()=>{
 const root=store(38*GiB);writeFileSync(join(root,"v1","census.json"),JSON.stringify({version:1,atMs:Date.now()-7*3_600_000,objects:2,bytes:48*GiB,classes:classes(38*GiB),holders:[]}));
 await expect(guardOf(root,reserve-2**30,[]).admit(2**20)).rejects.toBeInstanceOf(CasCapRefusalV1);
});
