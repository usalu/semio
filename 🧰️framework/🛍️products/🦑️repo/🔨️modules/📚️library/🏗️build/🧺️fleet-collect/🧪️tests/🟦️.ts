/** 🧺️ Contract: `repo fleet collect` writes a signed request that names closed classes for one worker, the worker's own role verifies it and runs its own collectors, and the requester waits a bounded time for the signed result; the leaked-image class removes only what its decision table releases; an independent Python oracle judges the table and the state machine.
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
import{createHash}from"node:crypto";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{FLEET_COLLECT_POLICY_V1 as P,createFleetCollectPickupV1,createFleetCollectRequestV1,createFleetCollectWorkerStateV1,fleetCollectLastV1,fleetCollectNamesV1,fleetCollectProblemV1,fleetCollectStateV1,fleetCollectTransitionV1,pickUpFleetCollectV1,readFleetCollectRequestV1,readFleetCollectResultV1,waitFleetCollectV1,writeFleetCollectRequestV1,type FleetCollectCollectorV1,type FleetCollectIoV1,type FleetCollectSigningV1,type FleetCollectWorkerPortsV1}from"../🟦️.ts";
import{collectLeakedImagesV1,decideLeakedImageV1,scanLeakedImagesV1,type LeakedImageFactsV1,type LeakedImagePortsV1}from"../🧹️leaked-images/🟦️.ts";
import{attachedImagesFromLosetupV1,attachedImagesFromPlistV1,imageHoldersFromLsofV1}from"../🔌️real/🟦️.ts";
import{fleetCollectArgumentsV1,fleetCollectLinesV1,runFleetCollectCliV1}from"../⌨️command/🟦️.ts";
import vectors from"./🧫️fixtures/🔣️.json"with{type:"json"};
import corpus from"../../🚢️fleet-status/🧪️tests/🧫️fixtures/🔣️.json"with{type:"json"};
import{formatFleetReportV1,formatFleetSummaryV1,summarizeFleetReportV1,summarizeFleetV1,validateFleetReportV1,validateFleetSummaryV1,type FleetFactsV1}from"../../🚢️fleet-status/🟦️.ts";

const SCHEMA=join(import.meta.dir,"..","🧬️schema","🔣️.json"),HOUR=3600000,NOW=Date.UTC(2026,10,29,12,0,0);
const oracle=(work:Record<string,unknown>):{decisions:{action:string;reason:string}[];states:string[];transitions:boolean[]}=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),SCHEMA],{input:JSON.stringify(work),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 return JSON.parse(run.stdout);
};

const memory=()=>{
 const dirs=new Map<string,Map<string,string>>(),dir=(origin:string)=>{if(!dirs.has(origin))dirs.set(origin,new Map());return dirs.get(origin)!;};
 const io:FleetCollectIoV1={origins:()=>[...dirs.keys()].sort(),files:origin=>[...dir(origin).keys()].sort(),read:(origin,name)=>dirs.get(origin)?.get(name),write:(origin,name,text)=>{dir(origin).set(name,text);},remove:(origin,name)=>{dirs.get(origin)?.delete(name);}};
 return{io,dir};
};
const signingOf=(origin:string):FleetCollectSigningV1=>{
 const mark=(who:string,role:string,label:string,text:string)=>`sig:${who}:${role}:${label}:${createHash("sha256").update(text).digest("hex")}`;
 return{sign:(role,label,text)=>({origin,signature:mark(origin,role,label,text)}),verify:async(who,role,label,text,signature)=>signature===mark(who,role,label,text)};
};

test("the leaked-image decision table equals its fixture and an independent Python oracle on 3000 random facts",()=>{
 for(const row of vectors.decisions)expect(decideLeakedImageV1(row.facts as LeakedImageFactsV1),row.name).toEqual(row.expect as {action:"keep"|"remove";reason:never});
 expect(oracle({decisions:vectors.decisions.map(row=>row.facts)}).decisions).toEqual(vectors.decisions.map(row=>row.expect));
 let seed=20261129;const next=(count:number):number=>{seed=(seed*1103515245+12345)%2147483648;return Math.floor(seed/65536)%count;};
 const edges=[0,1,599999,600000,600001,6*HOUR-1,6*HOUR,6*HOUR+1,48*HOUR];
 const facts:LeakedImageFactsV1[]=Array.from({length:3000},()=>({inside:next(8)!==0,declared:next(6)===0,mounted:([false,true,null] as const)[next(4)===3?2:next(2)],handles:next(5)===0?null:next(3),creator:(["alive","gone","none"] as const)[next(3)],ageMs:next(2)===0?edges[next(edges.length)]!:next(72*HOUR)}));
 const answered=oracle({decisions:facts}).decisions;
 facts.forEach((fact,at)=>expect(decideLeakedImageV1(fact),JSON.stringify(fact)).toEqual(answered[at] as never));
 expect(new Set(answered.map(row=>row.reason)).size).toBe(11);
});

test("the request state machine equals its fixture and the Python oracle; transitions never leave a final state",()=>{
 for(const row of vectors.states)expect(fleetCollectStateV1({expiresAtMs:row.expiresAtMs,nowMs:row.nowMs,...row.result===null?{}:{result:row.result as never}}),row.name).toBe(row.expect as never);
 expect(oracle({states:vectors.states}).states).toEqual(vectors.states.map(row=>row.expect));
 for(const row of vectors.transitions)expect(fleetCollectTransitionV1(row.from as never,row.to as never),`${row.from} to ${row.to}`).toBe(row.legal);
 expect(oracle({transitions:vectors.transitions}).transitions).toEqual(vectors.transitions.map(row=>row.legal));
});

const image=(root:string,path:string,hoursAgo:number,directory=false):string=>{
 const full=join(root,path);mkdirSync(dirname(full),{recursive:true});
 if(directory){mkdirSync(join(full,"bands"),{recursive:true});writeFileSync(join(full,"bands","0"),Buffer.alloc(2048,1));}else writeFileSync(full,Buffer.alloc(2048,1));
 const when=(NOW-hoursAgo*HOUR)/1000;
 if(directory){utimesSync(join(full,"bands","0"),when,when);utimesSync(join(full,"bands"),when,when);}
 utimesSync(full,when,when);return full;
};
const tree=()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"fleet-collect-"))),scratch=realpathSync(mkdtempSync(join(tmpdir(),"fleet-collect-scratch-")));
 const base=join(...P.leakedImages.ticketsDirectory,"🎆️26","🌙️11","☀️29","LANE");
 const make=(name:string,hours:number,directory=false)=>image(root,`${base}/🧰️scripts/${name}`,hours,directory);
 const made={old:make("old.sparseimage",7),young:make("young.dmg",1),mounted:make("mounted.dmg",7),held:make("held.dmg",7),alive:make("alive.dmg",7),gone:make("gone.dmg",0.3),bundle:make("bundle.sparsebundle",8,true),declaredByMarker:make("data/data.dmg",9),outside:image(scratch,"h197-udrw-32-abc/disk.sparseimage",9),cacheImage:image(root,".cache/b/r/fixed.dmg",90),skipped:image(root,`${base}/node_modules/pkg/x.vhdx`,90),scratch:image(root,".cache/scratch/61240-process-jHHe2l/h197-udrw-32-krZddG/i.dmg",7),cacheOld:image(root,".cache/f/old.img",9),partition:image(root,".cache/b/p/other.dmg",90)};
 writeFileSync(join(root,base,"🧰️scripts","data","image.json"),"{}");
 writeFileSync(made.alive+P.leakedImages.creatorSuffix,JSON.stringify({pid:111}));writeFileSync(made.gone+P.leakedImages.creatorSuffix,JSON.stringify({pid:222}));
 symlinkSync(made.old,join(root,base,"🧰️scripts","link.dmg"));
 writeFileSync(join(root,base,"🧰️scripts","notes.md"),"x");
 const holders:string[]=[],detached:string[]=[],detaching={ok:true},ports:LeakedImagePortsV1={now:()=>NOW,attached:async()=>new Map([[made.mounted,["/dev/disk9"]],[made.scratch,["/dev/disk10"]]]),detach:async devices=>{if(detaching.ok)detached.push(...devices);return detaching.ok;},holders:async path=>{holders.push(path.split("/").pop()!);return path.endsWith("held.dmg")?1:0;},alive:pid=>pid===111,scratchRoots:()=>[scratch]};
 return{root,scratch,made,ports,holders,detached,detaching,cleanup:()=>{rmSync(root,{recursive:true,force:true});rmSync(scratch,{recursive:true,force:true});}};
};

test("the scan judges every image with the table, asks the attach table and the holders only when nothing earlier keeps it, and follows no link",async()=>{
 const world=tree();
 try{
  const scan=await scanLeakedImagesV1(world.root,world.ports),byName=new Map(scan.rows.map(row=>[row.path.split("/").pop()!,row]));
  const verdict=(name:string)=>`${byName.get(name)?.action}:${byName.get(name)?.reason}`;
  expect(scan.complete).toBe(true);
  expect([...byName.keys()].sort()).toEqual(["bundle.sparsebundle","data.dmg","disk.sparseimage","alive.dmg","gone.dmg","held.dmg","i.dmg","mounted.dmg","old.img","old.sparseimage","young.dmg"].sort());
  expect(scan.roots).toContain(".cache/scratch");expect(scan.roots).toContain(".cache/f");expect(scan.roots).not.toContain(".cache/b");expect(byName.get("i.dmg")?.devices).toEqual(["/dev/disk10"]);expect(byName.get("old.img")?.devices).toEqual([]);
  expect(verdict("old.sparseimage")).toBe("remove:foreign-aged");expect(verdict("gone.dmg")).toBe("remove:creator-gone");expect(verdict("bundle.sparsebundle")).toBe("remove:foreign-aged");expect(verdict("disk.sparseimage")).toBe("remove:foreign-aged");
  expect(verdict("young.dmg")).toBe("keep:young");expect(verdict("mounted.dmg")).toBe("remove:attached-foreign-aged");expect(verdict("i.dmg")).toBe("remove:attached-foreign-aged");expect(verdict("old.img")).toBe("remove:foreign-aged");expect(verdict("held.dmg")).toBe("keep:open-handle");expect(verdict("alive.dmg")).toBe("keep:creator-alive");expect(verdict("data.dmg")).toBe("keep:declared-cache-image");
  expect(world.holders).toContain("mounted.dmg");expect(world.holders).not.toContain("data.dmg");expect(world.holders).not.toContain("other.dmg");expect(world.holders).toContain("young.dmg");
  expect(byName.get("bundle.sparsebundle")?.bytes).toBeGreaterThan(0);
 }finally{world.cleanup();}
});

test("an unreadable attach table keeps every image; a budget that ends the walk says so",async()=>{
 const world=tree();
 try{
  const blind=await scanLeakedImagesV1(world.root,{...world.ports,attached:async()=>null}),reasons=new Set(blind.rows.map(row=>row.reason));
  expect(blind.rows.some(row=>row.action==="remove")).toBe(false);expect(reasons.has("attach-unknown")).toBe(true);expect(blind.attachKnown).toBe(false);
  expect((await scanLeakedImagesV1(world.root,world.ports,{entryBudget:3})).complete).toBe(false);
 }finally{world.cleanup();}
});

test("collecting leaked images: a dry run removes nothing, a real run removes exactly the released images and their creator records, a declared cache image survives",async()=>{
 const world=tree(),said:string[]=[],removed:string[]=[];
 try{
  const dry=await collectLeakedImagesV1(world.root,world.ports,{dryRun:true,report:line=>said.push(line),remove:async path=>{removed.push(path);}});
  expect(removed).toEqual([]);expect(dry.items?.map(item=>item.path.split("/").pop()).sort()).toEqual(["bundle.sparsebundle","disk.sparseimage","gone.dmg","i.dmg","mounted.dmg","old.img","old.sparseimage"]);
  expect(dry.bytes).toBeGreaterThan(8000);expect(said.every(line=>line.includes(" / "))).toBe(true);expect(said.some(line=>line.startsWith("Would remove"))).toBe(true);
  expect(dry.kept?.map(row=>row.reason).sort()).toEqual(["creator-alive","declared-cache-image","open-handle","young"]);
  expect(dry.keptItems?.map(item=>`${item.path.split("/").pop()}:${item.reason}`).sort()).toEqual(["alive.dmg:creator-alive","data.dmg:declared-cache-image","held.dmg:open-handle","young.dmg:young"]);expect(dry.keptItems?.every(item=>item.bytes>0)).toBe(true);expect(said.some(line=>line.startsWith("Looked for images in")&&line.includes(".cache/scratch"))).toBe(true);expect(world.detached).toEqual([]);
  const{rmSync:erase}=await import("node:fs"),real=await collectLeakedImagesV1(world.root,world.ports,{dryRun:false,remove:async path=>{erase(path,{recursive:true,force:true});}});
  expect(real.bytes).toBe(dry.bytes);
  expect(world.detached.sort()).toEqual(["/dev/disk10","/dev/disk9"]);
  for(const gone of["old","gone","bundle","outside","mounted","scratch","cacheOld"] as const)expect(existsSync(world.made[gone]),gone).toBe(false);
  for(const stays of["young","held","alive","declaredByMarker","cacheImage","skipped","partition"] as const)expect(existsSync(world.made[stays]),stays).toBe(true);
  expect(existsSync(world.made.gone+P.leakedImages.creatorSuffix)).toBe(false);expect(existsSync(world.made.alive+P.leakedImages.creatorSuffix)).toBe(true);
  const failing=await collectLeakedImagesV1(world.root,world.ports,{dryRun:false,remove:async()=>{throw Error("busy");}});
  expect(failing.bytes).toBe(0);
  const again=tree();
  try{
   again.detaching.ok=false;const removedAgain:string[]=[],stuck=await collectLeakedImagesV1(again.root,again.ports,{dryRun:false,remove:async path=>{removedAgain.push(path);}});
   expect(stuck.kept?.find(row=>row.reason==="detach-failed")?.count).toBe(2);expect(stuck.keptItems?.filter(item=>item.reason==="detach-failed").map(item=>item.path.split("/").pop()).sort()).toEqual(["i.dmg","mounted.dmg"]);
   expect(removedAgain.some(path=>path.endsWith("mounted.dmg")||path.endsWith("i.dmg"))).toBe(false);expect(existsSync(again.made.mounted)&&existsSync(again.made.scratch)).toBe(true);
  }finally{again.cleanup();}
 }finally{world.cleanup();}
});

const world=(options:{busy?:string|null;collectors?:Record<string,FleetCollectCollectorV1>}={})=>{
 const store=memory(),clock={at:NOW};
 store.io.write("g1-server","ready.json","{}");store.io.write("g1-m07","ready.json","{}");store.io.write("g1-m02","ready.json","{}");
 const said:string[]=[],freed:FleetCollectCollectorV1=async({dryRun})=>({bytes:dryRun?500:1000,kept:[{reason:"young",count:2,bytes:30}],items:[{path:"a.sparseimage",bytes:1000,reason:"foreign-aged"}]});
 const ports=(origin:string):FleetCollectWorkerPortsV1=>({origin,io:store.io,signing:signingOf(origin),now:()=>clock.at,busy:()=>options.busy??null,collectors:options.collectors??{"leaked-images":freed,overlays:freed,"ticket-output":freed},report:line=>said.push(line)});
 const send=(classes:readonly string[],extra:{dryRun?:boolean;target?:string}={})=>{
  const request=createFleetCollectRequestV1({requester:"g1-server",target:extra.target??"g1-m07",classes,dryRun:extra.dryRun===true,nowMs:clock.at});
  return writeFleetCollectRequestV1(store.io,signingOf("g1-server"),request,clock.at);
 };
 const answer=(request:{id:string;requester:string;target:string})=>readFleetCollectResultV1(store.io,signingOf("g1-server"),request);
 const state=async(request:{id:string;requester:string;target:string;expiresAtMs:number})=>{const result=await answer(request);return fleetCollectStateV1({expiresAtMs:request.expiresAtMs,nowMs:clock.at,...result===undefined?{}:{result}});};
 return{store,clock,said,ports,send,answer,state};
};

test("a request travels: requested, picked up, done with the bytes per class; the result is signed, verifies, and `last` is kept",async()=>{
 const w=world(),request=w.send(["leaked-images","overlays"]);
 expect(await w.state(request)).toBe("requested");expect(fleetCollectProblemV1("Envelope",JSON.parse(w.store.io.read("g1-server",fleetCollectNamesV1.request(request.id))!))).toBeUndefined();
 expect(await pickUpFleetCollectV1(w.ports("g1-m07"),createFleetCollectWorkerStateV1())).toBe(1);
 const result=(await w.answer(request))!;
 expect(await w.state(request)).toBe("done");expect(result.bytes).toBe(2000);expect(result.classes.map(row=>row.state)).toEqual(["done","done"]);expect(result.classes[0]?.kept).toEqual([{reason:"young",count:2,bytes:30}]);
 expect(fleetCollectLastV1(w.store.io.read("g1-m07",P.lastName),NOW+90000)).toEqual({id:request.id,ageSeconds:90,state:"done",bytes:2000,dryRun:false});
 expect(w.said.some(line=>line.includes("Fleet collection")&&line.includes(" / "))).toBe(true);
 expect(await pickUpFleetCollectV1(w.ports("g1-m07"),createFleetCollectWorkerStateV1())).toBe(0);
});

test("a dry run reports what would be freed; the worker answers only the requests addressed to it",async()=>{
 const w=world(),mine=w.send(["leaked-images"],{dryRun:true}),other=w.send(["leaked-images"],{target:"g1-m02"});
 await pickUpFleetCollectV1(w.ports("g1-m07"),createFleetCollectWorkerStateV1());
 const result=(await w.answer(mine))!;
 expect(result.dryRun).toBe(true);expect(result.classes[0]?.state).toBe("dry-run");expect(result.bytes).toBe(500);
 expect(await w.state(other)).toBe("requested");expect(w.store.io.read("g1-m07",fleetCollectNamesV1.result(other.id))).toBeUndefined();
});

test("a class the worker does not know is refused with a typed reason while the others run; all unknown refuses the request",async()=>{
 const w=world(),mixed=createFleetCollectRequestV1({requester:"g1-server",target:"g1-m07",classes:["overlays"],dryRun:false,nowMs:NOW}),forged={...mixed,classes:["overlays","shell"]};
 writeFleetCollectRequestV1(w.store.io,signingOf("g1-server"),forged as never,NOW);
 const only={...mixed,id:"abcdefabcdef",classes:["shell","rm-rf"]};writeFleetCollectRequestV1(w.store.io,signingOf("g1-server"),only as never,NOW);
 await pickUpFleetCollectV1(w.ports("g1-m07"),createFleetCollectWorkerStateV1());
 const first=(await w.answer(mixed))!,second=(await w.answer(only))!;
 expect(first.state).toBe("done");expect(first.classes.map(row=>`${row.class}:${row.state}`)).toEqual(["overlays:done","shell:refused"]);expect(first.classes[1]?.refusal?.code).toBe("unknown-class");expect(first.classes[1]?.refusal?.de).toContain("keine Klasse");
 expect(second.state).toBe("refused");expect(second.refusal?.code).toBe("unknown-class");
 expect(()=>createFleetCollectRequestV1({requester:"a",target:"b",classes:["shell"],dryRun:false,nowMs:0})).toThrow("geschlossene Menge");
});

test("a forged request, a request of another worker's key and a busy worker are refused with typed reasons; an expired request is never run",async()=>{
 const w=world(),good=w.send(["overlays"]),forged=createFleetCollectRequestV1({requester:"g1-server",target:"g1-m07",classes:["overlays"],dryRun:false,nowMs:NOW,id:"111111111111"});
 writeFleetCollectRequestV1(w.store.io,signingOf("g1-m02"),forged,NOW);
 const late=createFleetCollectRequestV1({requester:"g1-server",target:"g1-m07",classes:["overlays"],dryRun:false,nowMs:NOW-2*P.expiryMilliseconds,id:"222222222222"});writeFleetCollectRequestV1(w.store.io,signingOf("g1-server"),late,NOW);
 const state=createFleetCollectWorkerStateV1();
 await pickUpFleetCollectV1(w.ports("g1-m07"),state);
 expect((await w.answer(forged))?.refusal?.code).toBe("bad-signature");expect((await w.answer(good))?.state).toBe("done");expect(w.store.io.read("g1-m07",fleetCollectNamesV1.result(late.id))).toBeUndefined();expect(await w.state(late)).toBe("expired");
 const busy=world({busy:"another collection"}),asked=busy.send(["overlays"]);
 await pickUpFleetCollectV1(busy.ports("g1-m07"),createFleetCollectWorkerStateV1());
 const refused=(await busy.answer(asked))!;
 expect(refused.state).toBe("refused");expect(refused.refusal?.code).toBe("busy");expect(refused.refusal?.en).toContain("another collection");expect(refused.refusal?.de).toContain("Bereinigung");
});

test("a failing collector fails only its class; a withdrawn request ends as cancelled with what was done",async()=>{
 const breaking=world({collectors:{overlays:async()=>{throw Error("disk exploded");},"leaked-images":async()=>({bytes:7})}}),one=breaking.send(["overlays","leaked-images"]);
 await pickUpFleetCollectV1(breaking.ports("g1-m07"),createFleetCollectWorkerStateV1());
 const done=(await breaking.answer(one))!;
 expect(done.classes.map(row=>row.state)).toEqual(["failed","done"]);expect(done.classes[0]?.refusal?.en).toContain("disk exploded");expect(done.bytes).toBe(7);
 const holder:{request?:{id:string}}={},cancel=world({collectors:{overlays:async()=>{cancel.store.io.remove("g1-server",fleetCollectNamesV1.request(holder.request!.id));return{bytes:3};},"leaked-images":async()=>({bytes:9})}});
 const request=cancel.send(["overlays","leaked-images"]);holder.request=request;
 await pickUpFleetCollectV1(cancel.ports("g1-m07"),createFleetCollectWorkerStateV1());
 const result=(await cancel.answer(request))!;
 expect(result.state).toBe("cancelled");expect(result.classes.map(row=>row.class)).toEqual(["overlays"]);
});

test("the pickup is throttled to its poll interval and a worker never publishes after a final state",async()=>{
 const w=world(),pickup=createFleetCollectPickupV1(w.ports("g1-m07")),request=w.send(["overlays"]);
 expect(await pickup.tick()).toBe(1);expect(await w.state(request)).toBe("done");
 const second=w.send(["overlays"]);w.clock.at+=P.pollMilliseconds-1;expect(await pickup.tick()).toBe(0);expect(await w.state(second)).toBe("requested");
 w.clock.at+=1;expect(await pickup.tick()).toBe(1);expect(await w.state(second)).toBe("done");
 for(let at=0;at<P.keepResults+3;at++){w.send(["overlays"]);w.clock.at+=P.pollMilliseconds;await pickup.tick();}
 expect(w.store.io.files("g1-m07").filter(name=>name.startsWith(P.resultPrefix)).length).toBe(P.keepResults);
});

test("the requester waits within its declared bound: it finishes when the worker answers, times out when none does and withdraws on cancel",async()=>{
 const w=world(),pickup=createFleetCollectPickupV1(w.ports("g1-m07")),request=w.send(["leaked-images"]),updates:string[]=[];
 const sleep=async(milliseconds:number)=>{w.clock.at+=milliseconds;await pickup.tick();};
 const waited=await waitFleetCollectV1({io:w.store.io,signing:signingOf("g1-server"),requester:"g1-server",targets:[{origin:"g1-m07",id:request.id,expiresAtMs:request.expiresAtMs}],waitSeconds:60,now:()=>w.clock.at,sleep,onUpdate:row=>updates.push(row.state)});
 expect(waited.outcome).toBe("finished");expect(updates).toEqual(["requested","done"]);expect(waited.rows[0]?.result?.bytes).toBe(1000);
 const none=world(),lost=none.send(["overlays"]),idle=await waitFleetCollectV1({io:none.store.io,signing:signingOf("g1-server"),requester:"g1-server",targets:[{origin:"g1-m07",id:lost.id,expiresAtMs:lost.expiresAtMs}],waitSeconds:10,now:()=>none.clock.at,sleep:async milliseconds=>{none.clock.at+=milliseconds;}});
 expect(idle.outcome).toBe("timeout");expect(idle.rows[0]?.state).toBe("requested");expect(none.store.io.read("g1-server",fleetCollectNamesV1.request(lost.id))).toBeDefined();
 const gone=world(),aborted=new AbortController(),dropped=gone.send(["overlays"]),stopped=await waitFleetCollectV1({io:gone.store.io,signing:signingOf("g1-server"),requester:"g1-server",targets:[{origin:"g1-m07",id:dropped.id,expiresAtMs:dropped.expiresAtMs}],waitSeconds:600,now:()=>gone.clock.at,sleep:async()=>{aborted.abort();},signal:aborted.signal});
 expect(stopped.outcome).toBe("cancelled");expect(gone.store.io.read("g1-server",fleetCollectNamesV1.request(dropped.id))).toBeUndefined();
});

test("the command: arguments are closed, a request is written per worker and answered, --no-wait prints the ids, status reads the answer, texts come in both languages",async()=>{
 expect(fleetCollectArgumentsV1(["collect","g1-m07","--what=leaked-images","--dry-run"])).toEqual({kind:"request",targets:["g1-m07"],all:false,classes:["leaked-images"],dryRun:true,wait:true,waitSeconds:P.waitSeconds,json:false});
 expect(fleetCollectArgumentsV1(["collect","--all","--no-wait","--lang=de"])).toMatchObject({all:true,classes:[...P.classes],wait:false});
 for(const bad of[["collect"],["collect","a","--all"],["collect","g1-m07","--what=shell"],["collect","g1-m07","--what="],["collect","g1-m07","--wait=0"],["collect","g1-m07","--no-wait","--wait=5"],["collect","g1-m07","--dry-run","--dry-run"],["collect","G1;rm"],["collect","status"],["collect","status","zzz"],["collect","g1-m07","--bogus"]])expect(()=>fleetCollectArgumentsV1(bad),bad.join(" ")).toThrow();
 const w=world(),pickup=createFleetCollectPickupV1(w.ports("g1-m07")),lines:string[]=[],ids=["aaaaaaaaaaaa","bbbbbbbbbbbb","cccccccccccc"];
 const ports={io:w.store.io,signing:signingOf("g1-server"),machine:{originId:"g1-server",storeRoot:"/store"},now:()=>w.clock.at,sleep:async(milliseconds:number)=>{w.clock.at+=milliseconds;await pickup.tick();},id:()=>ids.shift()!};
 const code=await runFleetCollectCliV1("/root",["collect","g1-m07","--what=leaked-images,overlays","--lang","en"],{},line=>lines.push(line),ports);
 expect(code).toBe(0);expect(lines[0]).toContain("Asked g1-m07 to collect leaked-images, overlays");expect(lines.some(line=>line.includes("leaked-images freed, "))).toBe(true);expect(lines.at(-1)).toContain("freed in");
 const german:string[]=[];await runFleetCollectCliV1("/root",["collect","g1-m07","--what=overlays","--no-wait","--lang","de"],{},line=>german.push(line),ports);
 expect(german[0]).toContain("gebeten");expect(german[1]).toContain("Anfrage bbbbbbbbbbbb");
 const status:string[]=[];expect(await runFleetCollectCliV1("/root",["collect","status","aaaaaaaaaaaa","--lang","en"],{},line=>status.push(line),ports)).toBe(0);expect(status[0]).toContain("done");
 expect(await runFleetCollectCliV1("/root",["collect","status","bbbbbbbbbbbb","--lang","en"],{},()=>{},ports)).toBe(2);
 await expect(runFleetCollectCliV1("/root",["collect","status","ffffffffffff","--lang","en"],{},()=>{},ports)).rejects.toThrow("No request ffffffffffff");
 await expect(runFleetCollectCliV1("/root",["collect","nobody","--lang","en"],{},()=>{},ports)).rejects.toThrow("not a worker");
 expect(readFleetCollectRequestV1(w.store.io,"g1-server","aaaaaaaaaaaa")?.classes).toEqual(["leaked-images","overlays"]);
});

test("the lines of an answer name the class, the bytes, what was kept and why, and a typed refusal, in both languages",()=>{
 const row={target:"g1-m07",id:"aaaaaaaaaaaa",state:"done" as const,result:{version:1 as const,kind:"collect-result" as const,id:"aaaaaaaaaaaa",requester:"g1-server",origin:"g1-m07",state:"done" as const,dryRun:true,startedAtMs:1,updatedAtMs:2,finishedAtMs:3000,durationMs:2000,bytes:56*2**30,progress:{done:2,total:2,current:null},classes:[{class:"leaked-images",state:"dry-run" as const,bytes:56*2**30,kept:[{reason:"young",count:3,bytes:3*2**30}],keptItems:[{path:".🧬semio/x/young.dmg",bytes:2**30,reason:"young"},{path:".cache/scratch/y/held.dmg",bytes:2**30,reason:"open-handle"}],items:[{path:".🧬semio/x/h197.sparseimage",bytes:56*2**30,reason:"attached-foreign-aged"}]},{class:"unit-cache",state:"refused" as const,bytes:0,kept:[],items:[],refusal:{code:"failed",en:"cannot tell",de:"kann nicht sagen"}}]}};
 const en=fleetCollectLinesV1("en",row).join("\n"),de=fleetCollectLinesV1("de",row).join("\n");
 expect(en).toContain("leaked-images would free, 56 GiB");expect(en).toContain("kept 3 (younger than its age limit), 3 GiB");expect(en).toContain("Kept .🧬semio/x/young.dmg: 1 GiB (younger than its age limit).");expect(en).toContain("Kept .cache/scratch/y/held.dmg: 1 GiB (a process holds it open).");expect(en).toContain("1 more kept items are not listed");expect(en).toContain("Would remove .🧬semio/x/h197.sparseimage: 56 GiB (attached, unchanged for longer than the age limit and nothing else holds it)");expect(en).toContain("refused, cannot tell");
 expect(de).toContain("würde freigeben");expect(de).toContain("behalten");expect(de).toContain("jünger als seine Altersgrenze");expect(de).toContain("angehängt, länger unverändert");expect(de).toContain("1 weitere behaltene Einträge");expect(de).toContain("abgelehnt, kann nicht sagen");
});

test("`repo fleet status` shows the last collection of a worker, its age and the bytes freed, in the detail and in the summary, both languages, and validates",()=>{
 const base=(corpus.cases as unknown as Array<{facts:Record<string,unknown>}>)[21]!.facts as unknown as FleetFactsV1&{workers:{rows:Array<Record<string,unknown>>}};
 const facts={...base,workers:{...base.workers,rows:base.workers.rows.map((row,at)=>at===0?{...row,liveness:"offline",collect:{id:"aaaaaaaaaaaa",ageSeconds:90,state:"done",bytes:5*2**30,dryRun:false}}:row)}} as unknown as FleetFactsV1;
 for(const language of["en","de"] as const){
  const report=summarizeFleetV1(facts,language);expect(validateFleetReportV1(report)).toEqual([]);
  const summary=summarizeFleetReportV1(report,20);expect(validateFleetSummaryV1(summary)).toEqual([]);
  const detail=formatFleetReportV1(language,report,20).join("\n"),brief=formatFleetSummaryV1(language,summary).join("\n");
  expect(detail).toContain(language==="en"?"freed 5 GiB":"5 GiB freigegeben");expect(brief).toContain(language==="en"?"last collection":"letzte Bereinigung");
 }
 expect(fleetCollectLastV1("not json",NOW)).toBeNull();expect(fleetCollectLastV1(undefined,NOW)).toBeNull();
});

test("the attach table of the machine, the loop devices and the holders of an image equal the independent Python oracle on the fixture texts",()=>{
 const asked=oracle({plists:vectors.plists.map(row=>row.text),losetups:vectors.losetups.map(row=>row.text),lsofs:vectors.lsofs}) as unknown as{plists:Record<string,string[]>[];losetups:Record<string,string[]>[];lsofs:number[]};
 const flat=(map:ReadonlyMap<string,readonly string[]>)=>Object.fromEntries(map);
 vectors.plists.forEach((row,at)=>expect(flat(attachedImagesFromPlistV1(row.text)),row.name).toEqual(asked.plists[at]!));
 vectors.losetups.forEach((row,at)=>expect(flat(attachedImagesFromLosetupV1(row.text)),row.name).toEqual(asked.losetups[at]!));
 vectors.lsofs.forEach((row,at)=>expect(imageHoldersFromLsofV1(row.text,row.self),row.name).toBe(asked.lsofs[at]!));
 expect(flat(attachedImagesFromPlistV1(vectors.plists[0]!.text))["/w/.cache/b/l/fixed.dmg"]).toEqual(["/dev/disk4"]);
 expect(flat(attachedImagesFromPlistV1(vectors.plists[1]!.text))).toEqual({"/tmp/h197-udrw-32-krZddG & co/i.dmg":["/dev/disk40"],"/tmp/nodisk.sparseimage":[],"/tmp/slices-only.dmg":["/dev/disk50"]});
 expect(vectors.lsofs.map(row=>imageHoldersFromLsofV1(row.text,row.self))).toEqual([1,0,2,0]);
});

test("every kept item travels with its size and reason, at most the declared maximum, and an overlong path or reason is cut so the signed record always validates",async()=>{
 const many=Array.from({length:P.maximumKeptItems+30},(_,at)=>({path:`p${at}`,bytes:at,reason:"young"}));
 const w=world({collectors:{"ticket-output":async()=>({bytes:0,kept:[{reason:"young",count:many.length+1,bytes:1}],keptItems:[{path:"x".repeat(400),bytes:5.7,reason:"r".repeat(80)},...many]})}}),request=w.send(["ticket-output"]);
 expect(await pickUpFleetCollectV1(w.ports("g1-m07"),createFleetCollectWorkerStateV1())).toBe(1);
 const result=(await w.answer(request))!,row=result.classes[0]!;
 expect(result.state).toBe("done");expect(row.keptItems).toHaveLength(P.maximumKeptItems);
 expect(row.keptItems?.[0]).toEqual({path:"x".repeat(300),bytes:5,reason:"r".repeat(60)});expect(row.keptItems?.[1]).toEqual({path:"p0",bytes:0,reason:"young"});
 expect(fleetCollectProblemV1("Result",result)).toBeUndefined();expect(fleetCollectProblemV1("Result",{...result,classes:[{...row,keptItems:[{path:"p",bytes:1}]}]})).toBeDefined();
});
