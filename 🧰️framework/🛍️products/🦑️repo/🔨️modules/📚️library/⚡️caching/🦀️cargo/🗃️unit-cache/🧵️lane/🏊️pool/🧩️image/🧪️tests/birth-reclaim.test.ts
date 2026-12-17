import{expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{appendNativeImageShardEventV1,type NativeImageShardLifecycleV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts";
import{ensureLaneImageV1,type LaneImagePortsV1,type LaneImageWorldV1}from"../🟦️.ts";

const GiB=1073741824;
test("a larger explicit minimum reclaims only idle shards and reports an unsatisfied floor",async()=>{
 const base=mkdtempSync(join(tmpdir(),"lane-reclaim-")),directory=join(base,"r"),root=join(directory,"m","u"),mounts=new Set([join(directory,"m")]),calls:string[]=[],floor=45e9;let free=floor+6*GiB,now=1000;
 mkdirSync(join(root,"l"),{recursive:true});mkdirSync(join(root,"locks"),{recursive:true});writeFileSync(join(directory,"fixed.dmg"),"");
 const lifecycle:NativeImageShardLifecycleV1={async create(){},async attach(layout){mounts.add(layout.mountPoint);},async detach(layout){mounts.delete(layout.mountPoint);},async retire(layout){calls.push(layout.id);free+=10*GiB;},async resize(){}};
 const ports:LaneImagePortsV1={directory,rule:{enabled:true,headroomPercent:100,volumeBytes:400e9,hostFreeReservePercent:100,roots:[{prefix:"u/l",pattern:"^[a-z0-9]{1,12}$",needBytes:8*GiB}]},platform:"darwin",hostFreeBytes:()=>free,hostFreeFloorBytes:()=>floor,holders:async layout=>layout.id==="held"?1:0,now:()=>++now,lifecycle,lock:async body=>body()};
 const world:LaneImageWorldV1={exists:()=>false,entries:()=>[],mounted:path=>mounts.has(path)};
 try{
  for(const[id,size]of[["held",20],["idle",10]]as const)appendNativeImageShardEventV1(directory,{type:"born",id,key:id,root:0,path:"u/l/"+id,capacityBytes:size*GiB,atMs:1});
  expect((await ensureLaneImageV1(root,"pnew0001",ports,world,7.5*GiB)).kind).toBe("birth");expect(calls).toEqual(["idle"]);
  const stuck={...ports,hostFreeBytes:()=>floor+6*GiB,holders:async()=>1};const refused=await ensureLaneImageV1(root,"pnew0002",stuck,world,7.5*GiB);
  expect(refused.kind).toBe("refused");expect(refused.detail).toContain("host-free (9.0 GiB > 6.0 GiB; floor/Boden");
 }finally{rmSync(base,{recursive:true,force:true});}
});
