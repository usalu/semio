/** 🎐️ Contract: when many disk images are attached, idle lanes go whole, the longest unused first and only as many as needed; their receipts are published first, and a lane that is claimed, live, held, reserved or has unsettled receipts stays.
 * @see ../../🟦️.ts @see ./🔣️.json @see ./🐍️.py */
import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{fileURLToPath}from"node:url";
import{nativeImageShardFoldV1,nativeImageShardLayoutV1,readNativeImageShardLedgerV1,type NativeImageShardLifecycleV1}from"../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts";
import{tryClaimV1}from"../../../../../🔒️lock/🟦️.ts";
import{UNIT_CACHE_POLICY_V1}from"../../../../../🔏️key/🟦️.ts";
import*as image from"../../🟦️.ts";
import vectors from"./🔣️.json"with{type:"json"};

const GiB=1073741824,scratch:string[]=[];afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

for(const row of vectors.cases)test(row.name,()=>{
 expect(image.laneImagesToLetGoV1({attached:row.attached,needed:row.needed,from:row.from,lanes:row.lanes})).toEqual({go:row.go,missing:row.missing});
});

test("the Python model chooses the same",()=>{
 const run=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(vectors),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual(vectors.cases.map(row=>({go:row.go,missing:row.missing})));
});

async function world(ids:readonly string[]){
 const base=mkdtempSync(join(tmpdir(),"lane-let-go-"));scratch.push(base);
 const directory=join(base,".cache","b","r"),root=join(directory,"m","u"),calls:string[]=[],mounts=new Set([join(directory,"m")]);
 mkdirSync(join(root,"l"),{recursive:true});mkdirSync(join(root,UNIT_CACHE_POLICY_V1.layout.locks),{recursive:true});writeFileSync(join(directory,"fixed.dmg"),"");
 const lifecycle:NativeImageShardLifecycleV1={
  async create(layout){calls.push("create:"+layout.id);mkdirSync(dirname(layout.image),{recursive:true});writeFileSync(layout.image,"content of "+layout.id);},
  async attach(layout){calls.push("attach:"+layout.id);mounts.add(layout.mountPoint);},
  async detach(layout){calls.push("detach:"+layout.id);mounts.delete(layout.mountPoint);},
  async retire(layout){calls.push("retire:"+layout.id);mounts.delete(layout.mountPoint);rmSync(layout.image,{force:true});},
  async resize(){}
 };
 let nowMs=1_000;
 const ports:image.LaneImagePortsV1={directory,rule:{enabled:true,headroomPercent:100,volumeBytes:400e9,roots:[{prefix:"u/l",pattern:"^[a-z0-9]{1,12}$",needBytes:8*GiB}]},platform:"darwin",hostFreeBytes:()=>200*GiB,now:()=>++nowMs,lifecycle,lock:async body=>body(),holders:async()=>0};
 const fake:image.LaneImageWorldV1={exists:()=>false,entries:()=>[],mounted:path=>mounts.has(path)};
 for(const[index,id]of ids.entries()){
  expect((await image.ensureLaneImageV1(root,id,ports,fake)).kind).toBe("birth");
  const lane=join(root,"l",id),at=new Date(Date.now()-(30-index)*3600e3);mkdirSync(lane,{recursive:true});utimesSync(lane,at,at);
 }
 calls.length=0;
 const live=()=>[...nativeImageShardFoldV1(readNativeImageShardLedgerV1(directory)).keys()].sort();
 return{directory,root,ports,fake,calls,mounts,live,mount:(id:string)=>join(root,"l",id)};
}
const names=(told:Awaited<ReturnType<typeof image.letIdleLaneImagesGoV1>>)=>({gone:told.gone.map(lane=>lane.id),missing:told.missing});
const go=async(w:Awaited<ReturnType<typeof world>>,attached:number,needed=0)=>names(await image.letIdleLaneImagesGoV1(w.root,w.ports,Date.now(),{attached,needed,from:24},w.fake));

test("the longest unused lane goes whole, its image with it, and the others stay",async()=>{
 const w=await world(["p01d001","pe0e001"]);
 expect(await go(w,24)).toEqual({gone:["p01d001"],missing:0});
 expect(w.calls).toEqual(["retire:p01d001"]);expect(w.live()).toEqual(["pe0e001"]);
});

test("a dry run names the lane and touches nothing",async()=>{
 const w=await world(["p01d001","pe0e001"]);
 mkdirSync(join(w.root,"l","p01d001","b"));writeFileSync(join(w.root,"l","p01d001","b","unit"),"12345");utimesSync(join(w.root,"l","p01d001"),new Date(7_000),new Date(7_000));
 const told=await image.letIdleLaneImagesGoV1(w.root,w.ports,Date.now(),{attached:24,needed:0,from:24},w.fake,true);
 expect(names(told)).toEqual({gone:["p01d001"],missing:0});expect(told.gone[0]!.lastUseMs).toBe(7_000);expect(told.gone[0]!.bytes).toBeGreaterThanOrEqual(5);
 expect(w.calls).toEqual([]);expect(w.live()).toEqual(["p01d001","pe0e001"]);
});

test("a lane whose receipts cannot be settled stays whole and the next one goes",async()=>{
 const w=await world(["p01d001","pe0e001"]);mkdirSync(join(w.root,"l","p01d001","b","semio-cargo-provenance"),{recursive:true});writeFileSync(join(w.root,"l","p01d001","b","semio-cargo-provenance","cargo-unit-provenance-x.json"),"{}");
 utimesSync(join(w.root,"l","p01d001"),new Date(1),new Date(1));
 expect(await go(w,24)).toEqual({gone:["pe0e001"],missing:0});
 expect(w.calls).toEqual(["retire:pe0e001"]);expect(w.live()).toEqual(["p01d001"]);
});

test("a lane a process holds stays",async()=>{
 const w=await world(["p01d001"]);
 expect(names(await image.letIdleLaneImagesGoV1(w.root,{...w.ports,holders:async()=>1},Date.now(),{attached:24,needed:0,from:24},w.fake))).toEqual({gone:[],missing:1});expect(w.calls).toEqual([]);
});

test("below the threshold no image is touched",async()=>{
 const w=await world(["p01d001"]);
 expect(await go(w,23,5)).toEqual({gone:[],missing:0});expect(w.calls).toEqual([]);
});

test("a claimed lane stays and is missing from the room made",async()=>{
 const w=await world(["p01d001"]),claim=tryClaimV1(join(w.root,UNIT_CACHE_POLICY_V1.layout.locks),"lane-p01d001")!;
 try{expect(await go(w,24)).toEqual({gone:[],missing:1});expect(w.calls).toEqual([]);}finally{claim.release();}
});

test("a lane with a name of its own stays, however long it was idle",async()=>{
 const w=await world(["lowpoly","pe0e001"]);
 expect(await go(w,24)).toEqual({gone:["pe0e001"],missing:0});expect(w.live()).toEqual(["lowpoly"]);
});

test("a lane that was used between the choice and its claim stays",async()=>{
 const w=await world(["p01d001"]);let asked=0;
 const holders=async()=>{if(++asked===1){const now=new Date();utimesSync(join(w.root,"l","p01d001"),now,now);}return 0;};
 expect(names(await image.letIdleLaneImagesGoV1(w.root,{...w.ports,holders},Date.now(),{attached:24,needed:0,from:24},w.fake))).toEqual({gone:[],missing:1});
 expect(w.calls).toEqual([]);expect(w.live()).toEqual(["p01d001"]);
});

test("the list says for each image whether it is attached, lies unattached or is only a record, with its measured bytes",async()=>{
 const w=await world(["p01d001","p02d002","p03d003"]),layouts=new Map([...nativeImageShardFoldV1(readNativeImageShardLedgerV1(w.directory)).values()].map(record=>[record.key,nativeImageShardLayoutV1(w.directory,record)]));
 w.mounts.delete(w.mount("p02d002"));w.mounts.delete(w.mount("p03d003"));rmSync(layouts.get("p03d003")!.image);
 const rows=Object.fromEntries(image.laneImageRowsV1(w.ports,w.fake).map(row=>[row.id,row]));
 expect([rows.p01d001!.state,rows.p02d002!.state,rows.p03d003!.state]).toEqual(["attached","not attached","record only"]);
 expect(rows.p01d001!.bytes).toBeGreaterThan(0);expect(rows.p02d002!.bytes).toBeGreaterThan(0);expect(rows.p03d003!.bytes).toBeLessThan(rows.p02d002!.bytes);
});

test("lanes with a name are listed with their bytes, numbered, reserved and product lanes are not",async()=>{
 const w=await world(["p01d001"]);for(const id of ["lowpoly-current","q12ab34",...UNIT_CACHE_POLICY_V1.pool.reserved])mkdirSync(join(w.root,"l",id),{recursive:true});
 writeFileSync(join(w.root,"l","lowpoly-current","unit"),"x".repeat(5000));
 const named=image.namedLanesV1(w.root);expect(named.map(lane=>lane.id)).toEqual(["lowpoly-current"]);expect(named[0]!.bytes).toBeGreaterThanOrEqual(5000);
 expect(Math.abs(named[0]!.lastUseMs-Date.now())).toBeLessThan(60_000);expect(named[0]!.agent).toBeUndefined();
 const at=Date.now()+3_600_000;writeFileSync(join(w.root,"l","lowpoly-current","lane.json"),JSON.stringify({usedMs:at,agent:"a-worker",workspace:"0123456789ab"}));
 expect(image.namedLanesV1(w.root)[0]).toMatchObject({lastUseMs:at,agent:"a-worker",workspace:"0123456789ab"});
 writeFileSync(join(w.root,"l","lowpoly-current","lane.json"),"{torn");expect(image.namedLanesV1(w.root)[0]!.agent).toBeUndefined();
});
