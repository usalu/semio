/** ⏳️ Contract: a fresh lane whose image was refused waits for room (bounded polls, progress in both languages, cancellable) and is born as soon as the room returns, never entering the home image; a lane whose image creation fails is given up after the birth wait; every acquisition starts one background relocation of the idle home lanes per process.
 * @see ../../📍️placement/🔣️.json
 * @see ../../📍️placement/🧪️tests/🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{nativeImageShardFoldV1,readNativeImageShardLedgerV1,type NativeImageShardLifecycleV1,type NativeImageShardRuleV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts";
import{UNIT_CACHE_POLICY_V1}from"../../../../🔏️key/🟦️.ts";
import{laneMessageV1}from"../../../../🚪️launch/🟦️.ts";
import{enterLaneV1,lanePathsV1,readLaneV1,recordLaneSizeV1}from"../../../🟦️.ts";
import type{LaneImagePortsV1,LaneImageWorldV1}from"../../🧩️image/🟦️.ts";
import{relocateIdleHomeLanesInBackgroundV1}from"../../🧩️image/🟦️.ts";
import{acquirePooledLaneV1}from"../../🟦️.ts";

const GiB=1073741824,owner={session:"s",agent:"a"},scratch:string[]=[];afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const rule:NativeImageShardRuleV1={enabled:true,headroomPercent:100,hostFreeReservePercent:66,roots:[{prefix:"u/l",pattern:"^[a-z0-9]{1,12}$",needBytes:8*GiB}]};
function world(hostFreeGiB:number,failing=false){
 const base=mkdtempSync(join(tmpdir(),"birth-wait-"));scratch.push(base);
 const directory=join(base,".cache","b","r"),root=join(directory,"m","u"),free={gib:hostFreeGiB},mounted=new Set<string>([join(directory,"m")]);
 mkdirSync(join(root,"l"),{recursive:true});mkdirSync(join(root,UNIT_CACHE_POLICY_V1.layout.locks),{recursive:true});writeFileSync(join(directory,"fixed.dmg"),"");
 const lifecycle:NativeImageShardLifecycleV1={async create(){if(failing)throw Error("hdiutil failed");},async attach(layout){mounted.add(layout.mountPoint);},async detach(layout){mounted.delete(layout.mountPoint);},async retire(layout){mounted.delete(layout.mountPoint);},async resize(){}};
 let now=1_000;
 const ports:LaneImagePortsV1={directory,rule,platform:"darwin",hostFreeBytes:()=>free.gib*GiB,now:()=>++now,lifecycle,lock:async body=>body()};
 const fake:LaneImageWorldV1={exists:existsSync,entries:path=>{try{return readdirSync(path);}catch{return[];}},mounted:path=>mounted.has(path)};
 return{directory,root,ports,fake,free,ledger:()=>nativeImageShardFoldV1(readNativeImageShardLedgerV1(directory))};
}
const request={crates:["fresh"],quotaBytes:Number.MAX_SAFE_INTEGER,owner};
const settle=(promise:Promise<unknown>)=>{const state={value:"waiting"};void promise.then(()=>{state.value="acquired";},()=>{state.value="failed";});return state;};

test("a refused birth waits with progress and is born when the room returns, never in the home image",async()=>{
 const w=world(3),said:[string,Record<string,string|number>][]=[];
 const pending=acquirePooledLaneV1(w.root,request,{ports:w.ports,world:w.fake,report:(kind,parameters)=>{said.push([kind,{...parameters}]);}}),state=settle(pending);
 await new Promise(done=>setTimeout(done,700));
 expect(state.value).toBe("waiting");
 expect(said.length).toBeGreaterThan(0);expect(said.every(row=>row[0]==="poolBirthWaiting")).toBe(true);expect(said[0]![1]).toMatchObject({reason:"host-free"});
 expect(w.ledger().size).toBe(0);expect(readdirSync(join(w.root,"l")).filter(name=>!name.startsWith("."))).toEqual([]);
 for(const language of["en","de"]as const){const text=laneMessageV1("poolBirthWaiting",{lane:"p1",reason:"host-free",seconds:7},language);expect(text).toContain("p1");expect(text).toContain("host-free");expect(text).not.toContain("{");}
 w.free.gib=40;
 const lane=await pending;
 try{expect(lane.choice).toBe("new");expect(w.ledger().has(lane.paths.id)).toBe(true);}finally{lane.release();}
});

test("waiting for room is cancelled by the signal of the command and leaves nothing behind",async()=>{
 const w=world(3),controller=new AbortController(),pending=acquirePooledLaneV1(w.root,request,{ports:w.ports,world:w.fake,signal:controller.signal}),state=settle(pending);
 await new Promise(done=>setTimeout(done,300));expect(state.value).toBe("waiting");
 controller.abort();
 await expect(pending).rejects.toBeDefined();
 expect(w.ledger().size).toBe(0);
});

test("an image that cannot be created is retried until the birth wait is over and then ends with the typed ENOSPC refusal in both languages",async()=>{
 const w=world(100,true);let offset=0;
 const pending=acquirePooledLaneV1(w.root,request,{ports:w.ports,world:w.fake,now:()=>Date.now()+offset}),state=settle(pending);
 await new Promise(done=>setTimeout(done,300));expect(state.value).toBe("waiting");
 offset=2*3_600_000;
 const error=await pending.then(()=>undefined,error=>error as Error&{code?:string});
 expect(error?.code).toBe("ENOSPC");expect(error?.message).toContain(" / ");
});

test("every acquisition starts one background relocation of the idle home lanes per process, cancelled by the signal of the command",async()=>{
 const w=world(100),lines:string[]=[];
 enterLaneV1(w.root,"pa0000a",owner,["other"],undefined,"/w/a").release();
 writeFileSync(join(lanePathsV1(w.root,"pa0000a").base,"unit.bin"),"unit");recordLaneSizeV1(w.root,"pa0000a",2*GiB,0,0);
 const record=readLaneV1(w.root,"pa0000a")!;writeFileSync(lanePathsV1(w.root,"pa0000a").metadata,JSON.stringify({...record,usedMs:1}));utimesSync(lanePathsV1(w.root,"pa0000a").metadata,new Date(0),new Date(0));
 const lane=await acquirePooledLaneV1(w.root,request,{ports:w.ports,world:w.fake,relocationReport:line=>lines.push(line)});
 try{
  const first=relocateIdleHomeLanesInBackgroundV1(w.root,w.ports,{world:w.fake}),second=relocateIdleHomeLanesInBackgroundV1(w.root,w.ports,{world:w.fake});
  expect(second,"one run per root at a time").toBe(first);
  await first;
  for(let waited=0;!w.ledger().has("pa0000a")&&waited<3000;waited+=50)await new Promise(done=>setTimeout(done,50));
  expect(w.ledger().has("pa0000a")).toBe(true);expect(w.ledger().has(lane.paths.id)).toBe(true);
  expect(lines.some(line=>line.includes("pa0000a")&&line.includes(" / "))).toBe(true);
 }finally{lane.release();}
});
