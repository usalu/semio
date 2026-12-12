/** 🧪️ Contract: a heavy command queues in the disk ledger before it waits for room and only starts when its image still has room after the commands queued before it have grown by their projection; the projection of a class is learned from solo runs and capped by the image share.
 * @see ../🧬️schema/🔣️.json
 * @see ./🐍️oracle/🐍️.py
 * @see ./🧫️fixtures/🔣️.json */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import {requirePinnedTestToolV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import cases from "./🧫️fixtures/🔣️.json";
import {DISK_RESERVATION_POLICY_V1,diskAheadV1,diskGrownProjectionBytesV1,diskPackageKeyV1,diskProjectionBytesV1,diskShareBytesV1,diskTargetKeyV1,liveDiskReservationsV1,openDiskReservationV1,queuedDiskWorkspacesV1,raiseDiskReservationV1,readDiskGrowthHistoryV1,watchDiskReservationV1,type DiskReservationRowV1} from "../🟦️.ts";

const roots:string[]=[],GIB=1024**3,fresh=():string=>{const root=mkdtempSync(join(tmpdir(),"disk-reservations-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

test("the policy is valid against its schema",()=>{
 const ajv=new Ajv({strict:false});
 expect(ajv.validate({...schema.definitions.Policy},DISK_RESERVATION_POLICY_V1),JSON.stringify(ajv.errors)).toBe(true);
 expect(ajv.validate({...schema.definitions.Cases},cases),JSON.stringify(ajv.errors)).toBe(true);
});

test("projection and queued bytes equal the fixtures and an independent Python implementation",()=>{
 const run=spawnSync(requirePinnedTestToolV1("python"),["-I",join(import.meta.dir,"./🐍️oracle/🐍️.py")],{input:JSON.stringify({policy:DISK_RESERVATION_POLICY_V1,cases}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const oracle=JSON.parse(run.stdout) as {projection:number[];packageKey:(string|null)[];ahead:{aheadBytes:number;rows:number}[];target:string[];share:number[];grown:number[]};
 cases.projection.forEach((row,at)=>{expect(diskProjectionBytesV1(row.input as never),row.name).toBe(row.expected);expect(oracle.projection[at],row.name).toBe(row.expected);});
 cases.packageKey.forEach((row,at)=>{const key=diskPackageKeyV1((row.input as {key:string}).key)??null;expect(key,row.name).toBe(row.expected);expect(oracle.packageKey[at],row.name).toBe(row.expected);});
 cases.target.forEach((row,at)=>{expect(diskTargetKeyV1(row.input as never),row.name).toBe(row.expected);expect(oracle.target[at],row.name).toBe(row.expected);});
 cases.share.forEach((row,at)=>{const input=row.input as {deltaBytes:number;runningRows:number};expect(diskShareBytesV1(input.deltaBytes,input.runningRows),row.name).toBe(row.expected);expect(oracle.share[at],row.name).toBe(row.expected);});
 cases.grown.forEach((row,at)=>{expect(diskGrownProjectionBytesV1(row.input as never),row.name).toBe(row.expected);expect(oracle.grown[at],row.name).toBe(row.expected);});
 cases.ahead.forEach((row,at)=>{
  const input=row.input as {rows:DiskReservationRowV1[];self:{id:string;atMs:number;image:string;projectedBytes?:number};usedNowBytes?:number;dead:string[];backfill?:{freeBytes:number;hardBytes:number;nowMs:number}};
  const got=diskAheadV1({rows:input.rows,self:input.self,usedNowBytes:input.usedNowBytes,alive:other=>!input.dead.includes(other.id),...input.backfill===undefined?{}:{backfill:input.backfill}});
  expect(got,row.name).toEqual(row.expected);expect(oracle.ahead[at],row.name).toEqual(row.expected);
 });
});

test("two commands queue in order, the second waits for the first and a finished solo run teaches its target",()=>{
 const directory=fresh(),now=1_000_000,first=openDiskReservationV1(directory,{operation:"cargo",image:"rust",expectedBytes:10*GIB,usedBytes:20*GIB,nowMs:now,clock:()=>now,workspace:"w1"}),second=openDiskReservationV1(directory,{operation:"cargo",image:"rust",expectedBytes:10*GIB,usedBytes:20*GIB,nowMs:now+1,clock:()=>now});
 const key="cargo|w1|test|profile=dev|-p=x|";
 expect(first.ahead(20*GIB)).toEqual({aheadBytes:0,rows:0});
 expect(second.ahead(20*GIB)).toEqual({aheadBytes:10*GIB,rows:1});
 expect(second.ahead(24*GIB).aheadBytes).toBe(6*GIB);
 expect([...queuedDiskWorkspacesV1(directory,now)]).toEqual(["w1"]);
 first.release(30*GIB);
 expect(second.ahead(30*GIB)).toEqual({aheadBytes:0,rows:0});
 expect(readDiskGrowthHistoryV1(directory,key),"a shared run records nothing").toEqual([]);
 second.release(36*GIB);
 expect(readDiskGrowthHistoryV1(directory,key),"the second ran alone at its end but queued while shared").toEqual([]);
 const solo=openDiskReservationV1(directory,{operation:"cargo",image:"rust",key,expectedBytes:4*GIB,usedBytes:10*GIB,nowMs:now+2,clock:()=>now});
 solo.release(28*GIB);
 expect(readDiskGrowthHistoryV1(directory,key)).toEqual([18*GIB]);
 expect(readDiskGrowthHistoryV1(directory,"cargo"),"a class is never learned").toEqual([]);
 expect(openDiskReservationV1(directory,{operation:"cargo",image:"rust",key,expectedBytes:4*GIB,usedBytes:0,nowMs:now+3,clock:()=>now}).row.projectedBytes).toBe(Math.ceil(18*GIB*1.15));
 expect(readdirSync(join(directory,DISK_RESERVATION_POLICY_V1.directory)).filter(name=>name.length===17&&name.endsWith(".json")).length,"only the last open row remains").toBe(1);
});

test("a row of a dead process or of an old run is dropped",()=>{
 const directory=fresh(),folder=join(directory,DISK_RESERVATION_POLICY_V1.directory),row=(id:string,pid:number,atMs:number)=>JSON.stringify({id,pid,atMs,operation:"cargo",image:"rust",projectedBytes:GIB,usedAtAdmissionBytes:0});
 openDiskReservationV1(directory,{operation:"cargo",image:"rust",expectedBytes:GIB,usedBytes:0,nowMs:Date.now()}).release(undefined);
 writeFileSync(join(folder,"dead.json"),row("dead",999999,Date.now()));writeFileSync(join(folder,"old.json"),row("old",process.pid,1));writeFileSync(join(folder,"live.json"),row("live",process.pid,Date.now()));
 expect(liveDiskReservationsV1(directory,Date.now(),DISK_RESERVATION_POLICY_V1,pid=>pid===process.pid).map(value=>value.id)).toEqual(["live"]);
 expect(existsSync(join(folder,"dead.json"))||existsSync(join(folder,"old.json"))).toBe(false);
});

test("a running command that outgrows its projection raises its row, so the commands behind it see what it takes",()=>{
 const directory=fresh(),now=1_000_000,open=(at:number,used:number)=>openDiskReservationV1(directory,{operation:"cargo",image:"rust",key:"cargo|w|test|profile=dev|-p=x|",expectedBytes:4*GIB,usedBytes:used,nowMs:at,clock:()=>now,imageCapacityBytes:40*GIB});
 const first=open(now,10*GIB),second=open(now+1,10*GIB);
 first.start(10*GIB);second.start(10*GIB);
 expect(second.ahead(10*GIB).aheadBytes).toBe(4*GIB);
 first.observe(26*GIB);second.observe(26*GIB);
 expect(first.row.projectedBytes,"8 GiB of its half reached 4 GiB: raised by the percent").toBe(Math.ceil(8*GIB*1.15));
 expect(liveDiskReservationsV1(directory,now).find(row=>row.id===first.row.id)?.projectedBytes,"the raise is on disk for the other processes").toBe(first.row.projectedBytes);
 expect(liveDiskReservationsV1(directory,now).find(row=>row.id===first.row.id)?.observedBytes).toBe(8*GIB);
 const third=open(now+2,26*GIB);
 expect(third.ahead(26*GIB).aheadBytes,"two raised rows less the growth since the oldest queued").toBe(2*Math.ceil(8*GIB*1.15)-16*GIB);
 first.release(26*GIB);second.release(26*GIB);
 expect(readDiskGrowthHistoryV1(directory,"cargo|w|test|profile=dev|-p=x|"),"a shared run is recorded by its own share").toEqual([8*GIB,8*GIB]);
 expect(readDiskGrowthHistoryV1(directory,"cargo|w|test|profile=dev|-p=x|"),"its package sibling learns the same").toEqual([8*GIB,8*GIB]);
 expect(open(now+3,0).row.projectedBytes,"the next run of the target is projected from its own history").toBe(Math.ceil(8*GIB*1.15));
});

test("the history is kept per target, bounded to the newest keys, and the watch looks at the image every interval",()=>{
 const directory=fresh(),now=5,ticks:(()=>void)[]=[];let used=0,stopped=false;
 const run=(key:string,bytes:number)=>{const reservation=openDiskReservationV1(directory,{operation:"cargo",image:"rust",key,expectedBytes:GIB,usedBytes:0,nowMs:now,clock:()=>now});reservation.start(0);reservation.release(bytes);};
 for(let at=0;at<DISK_RESERVATION_POLICY_V1.historyKeys+5;at++)run("k"+at,GIB);
 expect(readDiskGrowthHistoryV1(directory,"k0"),"the oldest key was dropped").toEqual([]);
 expect(readDiskGrowthHistoryV1(directory,"k"+(DISK_RESERVATION_POLICY_V1.historyKeys+4))).toEqual([GIB]);
 const reservation=openDiskReservationV1(directory,{operation:"cargo",image:"rust",expectedBytes:GIB,usedBytes:0,nowMs:now,clock:()=>now});reservation.start(0);
 const stop=watchDiskReservationV1(reservation,{used:()=>used,schedule:(tick,milliseconds)=>{expect(milliseconds).toBe(DISK_RESERVATION_POLICY_V1.observeMilliseconds);ticks.push(tick);return()=>{stopped=true;};}});
 used=3*GIB;ticks[0]!();
 expect(reservation.row.observedBytes).toBe(3*GIB);
 stop();expect(stopped).toBe(true);
});

test("a nested command shares the row of its enclosing command, waits behind what is queued before it and only raises it",()=>{
 const directory=fresh(),now=1_000_000,earlier=openDiskReservationV1(directory,{operation:"cargo",image:"rust",expectedBytes:10*GIB,usedBytes:20*GIB,nowMs:now,clock:()=>now}),outer=openDiskReservationV1(directory,{operation:"cargo",image:"rust",expectedBytes:4*GIB,usedBytes:20*GIB,nowMs:now+1,clock:()=>now});
 const inner=openDiskReservationV1(directory,{operation:"component",image:"rust",held:outer.row.id,expectedBytes:12*GIB,usedBytes:20*GIB,nowMs:now+2,clock:()=>now});
 expect(earlier.row.id).not.toBe(outer.row.id);
 expect(inner.nested).toBe(true);expect(inner.row.id).toBe(outer.row.id);
 expect(inner.ahead(20*GIB)).toEqual({aheadBytes:10*GIB,rows:1});
 inner.raise(12*GIB);expect(liveDiskReservationsV1(directory,now).find(row=>row.id===outer.row.id)?.projectedBytes).toBe(12*GIB);
 inner.start(20*GIB);inner.release(30*GIB,5*GIB);
 expect(liveDiskReservationsV1(directory,now).length,"the nested release leaves the enclosing row").toBe(2);
 expect(readDiskGrowthHistoryV1(directory,"component")).toEqual([]);
 expect(openDiskReservationV1(directory,{operation:"cargo",image:"host",held:outer.row.id,expectedBytes:40*GIB,usedBytes:0,nowMs:now+3,clock:()=>now}).nested,"a nested command that resolves another image still never queues behind its own parent").toBe(true);
 expect(openDiskReservationV1(directory,{operation:"component",image:"rust",held:"gone",expectedBytes:GIB,usedBytes:0,nowMs:now+3,clock:()=>now}).nested,"a stale id shields nothing").toBe(false);
 expect(raiseDiskReservationV1(directory,"gone",GIB)).toBe(false);
});

test("a target without history is projected from its package sibling, never from the usage of the image or from another package, and a solo run records its net growth",()=>{
 const directory=fresh(),now=1_000_000,capacity=40*GIB,sibling="cargo|w|test|profile=dev|--test=undo,-p=editor|",next="cargo|w|test|profile=dev|--test=pane,-p=editor|",other="cargo|w|test|profile=dev|--test=pane,-p=other|";
 const open=(key:string,used:number,at:number)=>openDiskReservationV1(directory,{operation:"cargo",image:"rust",key,expectedBytes:4*GIB,usedBytes:used,nowMs:at,clock:()=>now,imageCapacityBytes:capacity});
 const first=open(sibling,30*GIB,now);first.start(30*GIB);
 first.observe(54*GIB);first.observe(33*GIB);first.observe(70*GIB-GIB*30);first.observe(40*GIB);
 first.release(36*GIB);
 expect(readDiskGrowthHistoryV1(directory,sibling),"the net peak, not the churn of every rise").toEqual([24*GIB]);
 expect(readDiskGrowthHistoryV1(directory,"cargo|w|test|profile=dev|-p=editor|")).toEqual([24*GIB]);
 const probe=open(next,0,now+1),foreign=open(other,0,now+2);
 expect(probe.row.projectedBytes,"the sibling of the same package").toBe(Math.ceil(24*GIB*1.15));
 expect(foreign.row.projectedBytes,"another package keeps the package-size estimate").toBe(4*GIB);
 probe.release(undefined);foreign.release(undefined);
 for(const bytes of [6*GIB,6*GIB,7*GIB,6*GIB]){const run=open(next,10*GIB,now+3);run.start(10*GIB);run.release(10*GIB+bytes);}
 const outlier=open(next,0,now+4);outlier.start(0);outlier.release(200*GIB);
 expect(readDiskGrowthHistoryV1(directory,next).at(-1),"a sample never exceeds the share of the image one command may take").toBe(28*GIB);
 expect(open(next,0,now+5).row.projectedBytes,"the median ignores the outlier").toBe(Math.ceil(6*GIB*1.15));
});

test("a smaller command queued behind a larger one that cannot start runs ahead of it while the larger waited less than the aging bound, never once it started or aged, and the policy bound is shipped",()=>{
 const directory=fresh(),now=1_000_000,mark={freeBytes:5*GIB,hardBytes:GIB/2,nowMs:now+1};
 const head=openDiskReservationV1(directory,{operation:"cargo",image:"rust",expectedBytes:8*GIB,usedBytes:20*GIB,nowMs:now,clock:()=>now,pid:process.pid}),small=openDiskReservationV1(directory,{operation:"cargo",image:"rust",expectedBytes:4*GIB,usedBytes:20*GIB,nowMs:now+1,clock:()=>now+1,pid:process.pid});
 expect(DISK_RESERVATION_POLICY_V1.backfillAgingMilliseconds).toBe(300000);
 expect(small.ahead(20*GIB)).toEqual({aheadBytes:8*GIB,rows:1});
 expect(small.ahead(20*GIB,mark)).toEqual({aheadBytes:0,rows:0});
 expect(small.ahead(20*GIB,{...mark,nowMs:now+300000})).toEqual({aheadBytes:8*GIB,rows:1});
 expect(small.ahead(20*GIB,{...mark,freeBytes:3*GIB})).toEqual({aheadBytes:8*GIB,rows:1});
 head.start(20*GIB);
 expect(small.ahead(20*GIB,mark)).toEqual({aheadBytes:8*GIB,rows:1});
 head.release(20*GIB);small.release(20*GIB);
});

test("samples recorded under the old gross semantics are never read",()=>{
 const directory=fresh(),folder=join(directory,DISK_RESERVATION_POLICY_V1.directory),key="cargo|w|test|profile=dev|--test=a,-p=editor|";
 mkdirSync(folder,{recursive:true});writeFileSync(join(folder,"disk-growth.json"),JSON.stringify({[key]:[54*GIB,35*GIB],cargo:[38*GIB],"cargo|w|test|profile=dev|-p=editor|":[54*GIB]}));
 expect(readDiskGrowthHistoryV1(directory,key)).toEqual([]);
 expect(openDiskReservationV1(directory,{operation:"cargo",image:"rust",key,expectedBytes:4*GIB,usedBytes:0,nowMs:1,clock:()=>1,imageCapacityBytes:40*GIB}).row.projectedBytes).toBe(4*GIB);
});

test("a pressed image is looked at again and relieved once at a time before it runs out of space, a relaxed one is not",async()=>{
 const directory=fresh(),now=5,ticks:(()=>void)[]=[];let pressed=true,relieved=0,finish:()=>void=()=>undefined;
 const reservation=openDiskReservationV1(directory,{operation:"cargo",image:"rust",expectedBytes:GIB,usedBytes:0,nowMs:now,clock:()=>now});reservation.start(0);
 watchDiskReservationV1(reservation,{used:()=>GIB,pressed:()=>pressed,relieve:()=>{relieved++;return new Promise<void>(done=>{finish=done;});},schedule:tick=>{ticks.push(tick);return()=>undefined;}});
 ticks[0]!();ticks[0]!();
 expect(relieved,"a relief in flight is never started twice").toBe(1);
 finish();await Promise.resolve();await Promise.resolve();
 ticks[0]!();expect(relieved).toBe(2);
 finish();await Promise.resolve();await Promise.resolve();pressed=false;ticks[0]!();
 expect(relieved,"no relief while the image is above its low watermark").toBe(2);
 expect(DISK_RESERVATION_POLICY_V1.pressedObserveMilliseconds).toBeLessThan(DISK_RESERVATION_POLICY_V1.observeMilliseconds);
});
