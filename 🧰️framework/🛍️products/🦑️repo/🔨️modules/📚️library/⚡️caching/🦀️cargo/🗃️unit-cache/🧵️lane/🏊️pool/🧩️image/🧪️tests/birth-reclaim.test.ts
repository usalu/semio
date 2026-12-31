import{expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{appendNativeImageShardEventV1,type NativeImageShardLifecycleV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts";
import{ensureLaneImageV1,type LaneImagePortsV1,type LaneImageWorldV1}from"../🟦️.ts";

const GiB=1073741824;
test("a larger explicit minimum reclaims only idle shards and reports an unsatisfied floor",async()=>{
 const base=mkdtempSync(join(tmpdir(),"lane-reclaim-")),directory=join(base,"r"),root=join(directory,"m","u"),mounts=new Set([join(directory,"m")]),calls:string[]=[],floor=45e9;let free=floor+6*GiB,now=Date.now();
 mkdirSync(join(root,"l"),{recursive:true});mkdirSync(join(root,"locks"),{recursive:true});writeFileSync(join(directory,"fixed.dmg"),"");
 const lifecycle:NativeImageShardLifecycleV1={async create(){},async attach(layout){mounts.add(layout.mountPoint);},async detach(layout){mounts.delete(layout.mountPoint);},async retire(layout){calls.push(layout.id);free+=10*GiB;},async resize(){}};
 const ports:LaneImagePortsV1={directory,rule:{enabled:true,headroomPercent:100,volumeBytes:250e9,hostFreeReservePercent:100,roots:[{prefix:"u/l",pattern:"^[a-z0-9]{1,12}$",needBytes:8*GiB}]},platform:"darwin",hostFreeBytes:()=>free,hostFreeFloorBytes:()=>floor,holders:async layout=>layout.id==="held"?1:0,now:()=>++now,lifecycle,lock:async body=>body()};
 const world:LaneImageWorldV1={exists:()=>false,entries:()=>[],mounted:path=>mounts.has(path)};
 try{
  for(const id of["held","idle"]){const lane=join(root,"l",id),at=new Date(now-30*3600e3);mkdirSync(lane,{recursive:true});utimesSync(lane,at,at);}
  for(const[id,size]of[["held",20],["idle",10]]as const)appendNativeImageShardEventV1(directory,{type:"born",id,key:id,root:0,path:"u/l/"+id,capacityBytes:size*GiB,atMs:1});
  expect((await ensureLaneImageV1(root,"pnew0001",ports,world,7.5*GiB)).kind).toBe("birth");expect(calls).toEqual(["idle"]);
  const stuck={...ports,hostFreeBytes:()=>floor+6*GiB,holders:async()=>1};const refused=await ensureLaneImageV1(root,"pnew0002",stuck,world,7.5*GiB);
  expect(refused.kind).toBe("refused");expect(refused.detail).toBe("host-free");
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("a birth that lacks a little of what it needs clears idle images until it fits, never one used within twelve hours or of unknown use",async()=>{
 const base=mkdtempSync(join(tmpdir(),"lane-reclaim-")),floor=64*GiB;
 const world=(mounts:Set<string>):LaneImageWorldV1=>({exists:()=>false,entries:()=>[],mounted:path=>mounts.has(path)});
 const machine=(name:string,percent:number,above:number,holders:(id:string)=>number,hoursIdle:Readonly<Record<string,number>>={first:30,second:30,third:30,held:30})=>{
  const directory=join(base,name,"r"),root=join(directory,"m","u"),mounts=new Set([join(directory,"m")]),calls:string[]=[];let free=floor+above*GiB,now=Date.now();
  mkdirSync(join(root,"l"),{recursive:true});mkdirSync(join(root,"locks"),{recursive:true});writeFileSync(join(directory,"fixed.dmg"),"");
  for(const[id,hours]of Object.entries(hoursIdle)){const lane=join(root,"l",id),at=new Date(now-hours*3600e3);mkdirSync(lane,{recursive:true});utimesSync(lane,at,at);}
  const lifecycle:NativeImageShardLifecycleV1={async create(){},async attach(layout){mounts.add(layout.mountPoint);},async detach(layout){mounts.delete(layout.mountPoint);},async retire(layout){calls.push(layout.id);free+=5*GiB;},async resize(){}};
  const ports:LaneImagePortsV1={directory,rule:{enabled:true,headroomPercent:100,volumeBytes:460*GiB,hostFreeReservePercent:percent,roots:[{prefix:"u/l",pattern:"^[a-z0-9]{1,12}$",needBytes:8*GiB}]},platform:"darwin",hostFreeBytes:()=>free,hostFreeFloorBytes:()=>floor,holders:async layout=>holders(layout.id),now:()=>++now,lifecycle,lock:async body=>body()};
  for(const[id,size]of[["held",20],["first",16],["second",15],["third",14]]as const)appendNativeImageShardEventV1(directory,{type:"born",id,key:id,root:0,path:"u/l/"+id,capacityBytes:size*GiB,atMs:1});
  return{root,ports,calls,world:world(mounts)};
 };
 try{
  const near=machine("near",100,13.9,id=>id==="held"?1:0);
  expect((await ensureLaneImageV1(near.root,"pnew0003",near.ports,near.world,14*GiB)).kind).toBe("birth");expect(near.calls).toEqual(["first"]);
  const share=machine("share",17,20,id=>id==="held"?1:0);
  expect((await ensureLaneImageV1(share.root,"pnew0004",share.ports,share.world,14*GiB)).kind).toBe("birth");expect(share.calls).toEqual(["first"]);
  const busy=machine("busy",100,13.9,()=>1),refused=await ensureLaneImageV1(busy.root,"pnew0005",busy.ports,busy.world,14*GiB);
  expect(refused.kind).toBe("refused");expect(refused.detail).toBe("host-free");expect(busy.calls).toEqual([]);
  const warm=machine("warm",100,13.9,()=>0,{held:1,first:1,second:30,third:11});
  expect((await ensureLaneImageV1(warm.root,"pnew0007",warm.ports,warm.world,14*GiB)).kind).toBe("birth");expect(warm.calls).toEqual(["second"]);
  const allWarm=machine("all-warm",100,13.9,()=>0,{held:1,first:1,second:2,third:11}),left=await ensureLaneImageV1(allWarm.root,"pnew0008",allWarm.ports,allWarm.world,14*GiB);
  expect(left.kind).toBe("refused");expect(left.detail).toBe("host-free");expect(allWarm.calls).toEqual([]);
  const unknown=machine("unknown",100,13.9,()=>0,{}),kept=await ensureLaneImageV1(unknown.root,"pnew0009",unknown.ports,unknown.world,14*GiB);
  expect(kept.kind).toBe("refused");expect(unknown.calls).toEqual([]);
  const roomy=machine("roomy",100,40,()=>0);
  expect((await ensureLaneImageV1(roomy.root,"pnew0006",roomy.ports,roomy.world,14*GiB)).kind).toBe("birth");expect(roomy.calls).toEqual([]);
 }finally{rmSync(base,{recursive:true,force:true});}
});
