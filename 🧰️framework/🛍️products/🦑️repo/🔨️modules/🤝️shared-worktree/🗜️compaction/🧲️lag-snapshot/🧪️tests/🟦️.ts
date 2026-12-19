/** 🧪️ Plays the language-agnostic fixture of snapshot on lag (`🧫️fixtures/🔣️.json`) against the TypeScript rules; the Rust twin plays the same file and an independent Python oracle recomputes the vectors. Also the election on a real store folder (exactly one winner per claim, the server first, a failed server falls back), the back-off and the cool-down, the cancellation, and the joiner switch with real replicas: a joiner that lags behind a stale snapshot adopts the fresh one the elected peer published and follows only the tail.
 * @see ../🧬️schema/🔣️.json
 * @see ../🟦️.ts
 * @see ./🐍️.py */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {LAG_SNAPSHOT_POLICY_V1,claimLagSnapshotV1,createLagSnapshotV1,lagBackoffV1,lagDecideV1,lagDirectoryV1,lagMinutesV1,lagRankV1,lagJumpV1,lagRateV1,lagVerdictV1,lagViewV1,readLagRecordsV1,type LagDecisionV1,type LagSnapshotPolicyV1,type LagViewV1} from "../🟦️.ts";
import {listSnapshotsV1} from "../../🟦️.ts";
import {listOriginsV1,readHeadV1,readNewestSnapshotV1,type FleetCursorV1,type FleetHeadV1} from "../../../📒️journal/🟦️.ts";
import {closeReplicaV1,followOnceV1,joinV1,openReplicaV1,publishOnceV1,seedV1,snapshotV1,type ReplicaOptionsV1,type ReplicaV1} from "../../../🔁️replica/🟦️.ts";

type Fixture={verdict:{name:string;behindEvents:number;ratePerMinute:number|null;newestSavesEvents:number|null;expected:string;expectedMinutes:number|null}[];rate:{name:string;samples:{atMs:number;behind:number}[];nowMs:number;expected:number|null}[];rank:{name:string;number:number;origin:string;failures:number;expected:number}[];decision:{name:string;input:{nowMs:number;needed:boolean;eligible:boolean;rank:number;readySinceMs:number|null;view:LagViewV1};expected:string;expectedWaitMs:number;expectedNumber:number|null}[]};
const fixture=JSON.parse(readFileSync(join(import.meta.dir,"🧫️fixtures","🔣️.json"),"utf8")) as Fixture;
const scratch:string[]=[];
const temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`lag-snapshot-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});},120_000);
const P=LAG_SNAPSHOT_POLICY_V1;

test("the fixture follows its schema, the policy declares both bounds and every text exists in both languages",()=>{
 const check=new Ajv({strict:false,allowUnionTypes:true}).compile({$ref:"#/definitions/Fixture",definitions:schema.definitions});
 expect(check(fixture),JSON.stringify(check.errors?.[0])).toBe(true);
 for(const verdict of ["ok","switch","publish"])expect(fixture.verdict.some(row=>row.expected===verdict),verdict).toBe(true);
 for(const action of ["none","cooldown","ineligible","held","backoff","staggering","claim"])expect(fixture.decision.some(row=>row.expected===action),action).toBe(true);
 expect(P.lagEvents).toBeGreaterThan(0);expect(P.catchUpMinutes).toBeGreaterThan(0);expect(P.switchSavesEvents).toBeLessThan(P.lagEvents);
 expect(P.cooldownMilliseconds).toBeGreaterThanOrEqual(P.leaseMilliseconds);expect(P.beatMilliseconds*3).toBeLessThanOrEqual(P.leaseMilliseconds);
 const placeholders=(text:string)=>[...text.matchAll(/\{(\w+)\}/gu)].map(match=>match[1]!).sort();
 for(const [key,text] of Object.entries(P.texts)){expect(text.en.length,key).toBeGreaterThan(0);expect(text.de.length,key).toBeGreaterThan(0);expect(placeholders(text.de),key).toEqual(placeholders(text.en));}
});

test("the verdict, the pace, the rank and the decision equal the fixture",()=>{
 for(const row of fixture.verdict){
  expect(lagVerdictV1({behindEvents:row.behindEvents,ratePerMinute:row.ratePerMinute,newestSavesEvents:row.newestSavesEvents}),row.name).toBe(row.expected);
  const minutes=lagMinutesV1(row.behindEvents,row.ratePerMinute);
  if(row.expectedMinutes===null)expect(minutes,row.name).toBeNull();else expect(minutes!,row.name).toBeCloseTo(row.expectedMinutes,9);
 }
 for(const row of fixture.rate){const rate=lagRateV1(row.samples,row.nowMs);if(row.expected===null)expect(rate,row.name).toBeNull();else expect(rate!,row.name).toBeCloseTo(row.expected,9);}
 for(const row of fixture.jump)expect(lagJumpV1(row),row.name).toBe(row.expected);
 for(const row of fixture.rank)expect(lagRankV1(row.number,row.origin,row.failures),row.name).toBeCloseTo(row.expected,12);
 for(const row of fixture.decision){const got=lagDecideV1(row.input);expect([got.action,got.waitMs,got.number??null],row.name).toEqual([row.expected,row.expectedWaitMs,row.expectedNumber]);}
 expect([1,2,3,4,5,6].map(failures=>lagBackoffV1(failures))).toEqual([600000,1200000,2400000,3600000,3600000,3600000]);expect(lagBackoffV1(0)).toBe(0);
});

test("an independent python oracle agrees with every vector",()=>{
 const run=spawnSync(process.env.SEMIO_PYTHON??"python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(run.status,run.stdout+run.stderr).toBe(0);
});

test("a claim is created exclusively: of many hosts that race for one number exactly one wins, and the view follows the records",()=>{
 const directory=lagDirectoryV1(temp("claims"));
 const wins=["g1-m03","g1-m07","g1-m14","g1-server","g1-m20"].map(origin=>claimLagSnapshotV1(directory,{version:1,number:1,origin,claimedMs:5,joiners:["g1-m21"]}));
 expect(wins.filter(Boolean).length).toBe(1);
 expect(readLagRecordsV1(directory).claims.length).toBe(1);
 expect(lagViewV1(readLagRecordsV1(directory,100)).latest).toMatchObject({number:1,outcome:null,lastBeatMs:5});
 const torn=join(directory,"claim-0002.json");writeFileSync(torn,"{\"number\":");
 expect(lagViewV1(readLagRecordsV1(directory,777)).latest).toMatchObject({number:2,origin:"unknown",lastBeatMs:777});
});

const NOW0=9_000_000_000_000;
const heads=(rows:Record<string,{segment:number;bytes:number;events:number}>):ReadonlyMap<string,FleetHeadV1|undefined>=>new Map(Object.entries(rows).map(([origin,head])=>[origin,{...head,hlc:"x"} as unknown as FleetHeadV1]));
const cursors=(segment:number,bytes:number)=>({"g1-server":{segment,bytes}} as Record<string,FleetCursorV1>);
const HEADS=heads({"g1-server":{segment:1500,bytes:1000,events:1000}});
const tiny:LagSnapshotPolicyV1={...P,lagEvents:1000,catchUpMinutes:60,switchSavesEvents:500,tickMilliseconds:0,electionWindowMilliseconds:10_000,leaseMilliseconds:60_000,beatMilliseconds:5_000,cooldownMilliseconds:120_000,backoffBaseMilliseconds:30_000,backoffMaximumMilliseconds:120_000,sampleMinimumMilliseconds:1_000,keepClaims:4,minimumFreeBytes:0};
type Host={origin:string;published:string[];said:string[];reports:unknown[];controller:AbortController;runner:ReturnType<typeof createLagSnapshotV1>;fail:{on:boolean};sync:{on:boolean};behind:{events:number}};
function host(store:string,origin:string,clock:{now:number},newest:()=>Promise<{cursors:Record<string,FleetCursorV1>}|undefined>):Host{
 const state:Host={origin,published:[],said:[],reports:[],controller:new AbortController(),fail:{on:false},sync:{on:true},behind:{events:0},runner:undefined as never};
 const attestations=async()=>({"g1-m21":{wallMs:clock.now,cursors:cursors(0,0)},[origin]:{wallMs:clock.now,cursors:cursors(1500,1000)}});
 (state as {runner:Host["runner"]}).runner=createLagSnapshotV1({storeRoot:store,originId:origin,now:()=>clock.now,signal:state.controller.signal,policy:tiny,heads:async()=>HEADS,attestations,newest,own:async()=>({sync:state.sync.on,behindEvents:state.behind.events,freeBytes:null}),
  publish:async(signal,progress)=>{progress(1,2);progress(2,2);if(state.fail.on)throw Error("disk full");if(signal?.aborted)throw Error("aborted");state.published.push(origin);return {file:`snapshots/${origin}/${state.published.length}.json`,entries:42};},
  say:line=>state.said.push(line),report:request=>{state.reports.push(request);}});
 return state;
}
const settled=async(ms=20)=>new Promise<void>(done=>{setTimeout(done,ms);});

test("the election: every host sees the joiner, the group server publishes first on a clean record and the others hold, the snapshot starts a cool-down, and the status of each host says what it thinks",async()=>{
 const store=temp("election"),clock={now:NOW0},none=async()=>undefined;
 const hosts=["g1-m03","g1-m14","g1-server","g1-m20"].map(origin=>host(store,origin,clock,none));
 const states:string[]=[];
 for(const who of hosts)states.push(await who.runner.tick());
 expect(states.filter(state=>state==="publishing").length,"the server has rank 0, all others wait their place").toBe(1);
 await settled();
 expect(hosts.map(who=>who.published.length)).toEqual([0,0,1,0]);
 expect(hosts[2]!.said.some(line=>line.includes("publishes a fresh snapshot for g1-m21")&&line.includes("veröffentlicht einen frischen Schnappschuss"))).toBe(true);
 expect(hosts[2]!.said.some(line=>line.includes("published snapshot")&&line.includes("veröffentlicht"))).toBe(true);
 expect(hosts[2]!.said.some(line=>line.includes("writing the fresh snapshot"))).toBe(true);
 clock.now+=2_000;
 const later:string[]=[];for(const who of hosts)later.push(await who.runner.tick());
 expect(later.filter(state=>state==="publishing").length).toBe(0);
 expect(later.every(state=>state==="cooldown"||state==="watching"),later.join()).toBe(true);
 const status=JSON.parse(readFileSync(join(store,"v1","origins","g1-m20",P.statusName),"utf8")) as {state:string;joiners:{origin:string;verdict:string;behindEvents:number}[]};
 expect(status.joiners).toMatchObject([{origin:"g1-m21",verdict:"publish"}]);expect(status.joiners[0]!.behindEvents).toBeGreaterThan(tiny.lagEvents);
 expect(JSON.parse(readFileSync(join(store,"v1","origins","g1-server",P.statusName),"utf8")).state).toBe("cooldown");
 const records=readLagRecordsV1(lagDirectoryV1(store));expect(records.claims.map(claim=>claim.origin)).toEqual(["g1-server"]);expect([...records.outcomes.values()].map(outcome=>outcome.state)).toEqual(["published"]);
});

test("a failed publication backs off, the failed server loses its first place, another host publishes after the back-off, and the third failure files a blocker",async()=>{
 const store=temp("failure"),clock={now:NOW0},none=async()=>undefined;
 const server=host(store,"g1-server",clock,none),workers=["g1-m03","g1-m14","g1-m20"].map(origin=>host(store,origin,clock,none));
 server.fail.on=true;
 expect(await server.runner.tick()).toBe("publishing");await settled();
 expect(server.said.some(line=>line.includes("the snapshot failed (disk full)")&&line.includes("schlug fehl"))).toBe(true);
 const first=await Promise.all(workers.map(who=>who.runner.tick()));
 expect(first.every(state=>state==="backoff"),first.join()).toBe(true);
 clock.now+=tiny.backoffBaseMilliseconds+1;
 expect(await server.runner.tick(),"the failed server has no first place any more").not.toBe("publishing");
 const order=workers.map(who=>[lagRankV1(2,who.origin,1,tiny),who] as const).sort((left,right)=>left[0]-right[0]),winner=order[0]![1];
 clock.now+=Math.ceil(order[0]![0]*tiny.electionWindowMilliseconds)+1;
 const states:string[]=[];for(const [,who] of order)states.push(await who.runner.tick());
 await settled();
 expect(states[0],states.join()).toBe("publishing");expect(winner.published).toEqual([winner.origin]);
 expect(readLagRecordsV1(lagDirectoryV1(store)).claims.map(claim=>claim.number)).toEqual([1,2]);
 const failing=host(store,"g1-m07",clock,none);failing.fail.on=true;
 const view=()=>lagViewV1(readLagRecordsV1(lagDirectoryV1(store)));
 expect(view().lastPublishedMs).not.toBeNull();expect(view().failures.count).toBe(0);
});

test("three failures in a row file one blocker request with the cause and the count; a cancelled publication costs no attempt and an ineligible host never claims",async()=>{
 const store=temp("blocker"),clock={now:NOW0},none=async()=>undefined,who=host(store,"g1-m03",clock,none);
 who.fail.on=true;
 for(let look=0;look<8&&readLagRecordsV1(lagDirectoryV1(store)).outcomes.size<3;look++){clock.now+=1_000_000;await who.runner.tick();await settled();}
 expect(readLagRecordsV1(lagDirectoryV1(store)).outcomes.size).toBe(3);
 expect(who.reports).toEqual([{cause:"disk full",failures:3}]);
 const quiet=temp("cancel"),other=host(quiet,"g1-server",clock,none);
 other.controller.abort();
 expect(await other.runner.tick()).toBe("publishing");await settled();
 const outcome=[...readLagRecordsV1(lagDirectoryV1(quiet)).outcomes.values()][0]!;
 expect(outcome.state).toBe("cancelled");expect(lagViewV1(readLagRecordsV1(lagDirectoryV1(quiet))).failures.count).toBe(0);
 const idle=temp("ineligible"),mute=host(idle,"g1-m03",clock,none);mute.sync.on=false;
 clock.now+=1_000_000;
 expect(await mute.runner.tick()).toBe("ineligible");mute.sync.on=true;mute.behind.events=tiny.eligibleBehindEvents+1;clock.now+=1;
 expect(await mute.runner.tick()).toBe("ineligible");expect(existsSync(lagDirectoryV1(idle))).toBe(false);
});

test("a joiner that the newest snapshot already saves is told to switch and no host publishes; the pace of a joiner needs two looks",async()=>{
 const store=temp("switch"),clock={now:NOW0},fresh=async()=>({cursors:cursors(1499,100)}),who=host(store,"g1-server",clock,fresh);
 expect(await who.runner.tick()).toBe("watching");
 expect(who.runner.joiners()).toMatchObject([{origin:"g1-m21",verdict:"switch",ratePerMinute:null}]);
 expect(who.said.some(line=>line.includes("jumps to it and follows the tail")&&line.includes("springt darauf"))).toBe(true);
 expect(existsSync(lagDirectoryV1(store))).toBe(false);
 clock.now+=120_000;await who.runner.tick();
 expect(who.runner.joiners()[0]!.ratePerMinute).toBe(0);
});

test("a cold joiner that read the whole journal and applies it slowly is hopeless by its queue, not by its cursors, whatever its sync flag says (the shape of m21: 667359 events incoming, 12 a minute)",()=>{
 const {lagJoinersV1}=require("../🟦️.ts") as typeof import("../🟦️.ts");
 const samples=new Map(),attestation=(incoming:number,wallMs:number)=>({"g1-m21":{wallMs,sync:false,cursors:cursors(1500,1000),queue:{incoming}}});
 const first=lagJoinersV1({self:"g1-server",nowMs:NOW0,attestations:attestation(667_359,NOW0),heads:HEADS,newest:{cursors:cursors(0,0)},samples:new Map()});
 expect(first).toMatchObject([{origin:"g1-m21",behindEvents:667_359,ratePerMinute:null,verdict:"publish"}]);
 expect(first[0]!.newestSavesEvents,"a snapshot as far behind the heads as the joiner saves it nothing").toBeLessThan(P.switchSavesEvents);
 const fresh=lagJoinersV1({self:"g1-server",nowMs:NOW0,attestations:attestation(667_359,NOW0),heads:HEADS,newest:{cursors:cursors(1499,100)},samples:new Map()});
 expect(fresh,"a snapshot close to the heads saves the queue and the joiner only has to switch").toMatchObject([{verdict:"switch"}]);
 lagJoinersV1({self:"g1-server",nowMs:NOW0,attestations:attestation(667_359,NOW0),heads:HEADS,newest:undefined,samples});
 const second=lagJoinersV1({self:"g1-server",nowMs:NOW0+300_000,attestations:attestation(667_359-60,NOW0+300_000),heads:HEADS,newest:undefined,samples});
 expect(second[0]!.ratePerMinute).toBeCloseTo(12,6);expect(second[0]!.minutes!).toBeGreaterThan(P.catchUpMinutes);expect(second[0]!.verdict).toBe("publish");
 expect(lagJoinersV1({self:"g1-server",nowMs:NOW0+4_000_000,attestations:attestation(1,NOW0),heads:HEADS,newest:undefined,samples:new Map()}),"an attestation older than the bound is not read").toEqual([]);
 expect(lagJoinersV1({self:"g1-m21",nowMs:NOW0,attestations:attestation(1_000_000,NOW0),heads:HEADS,newest:undefined,samples:new Map()}),"a host never judges itself").toEqual([]);
});

const fast={pollMilliseconds:10,scanSeconds:1,debounceMilliseconds:5,persistMilliseconds:0,space:async()=>({free:2**40,total:2**41})};
type Machine={options:ReplicaOptionsV1;replica?:ReplicaV1};
let stamp=1_700_000_000;
const machine=(name:string,store:string,compaction?:ReplicaOptionsV1["compaction"]):Machine=>({options:{worktree:temp(name),storeRoot:store,originId:name,groupId:"g1",...fast,...compaction===undefined?{}:{compaction}}});
const put=(who:Machine,path:string,text:string)=>{const file=join(who.options.worktree,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);utimesSync(file,stamp,stamp);stamp++;};
const open=async(who:Machine)=>{who.replica=await openReplicaV1(who.options,()=>{});return who.replica;};
const shut=async(who:Machine)=>{if(who.replica){await closeReplicaV1(who.replica);who.replica=undefined;}};

test("the joiner switch with real replicas: a joiner behind a stale snapshot is hopeless, the elected peer publishes a fresh snapshot, and the joiner jumps to it and follows only the tail instead of replaying the journal",async()=>{
 const store=temp("real"),a=machine("a",store),b=machine("b",store);
 put(a,".gitignore",".cache\nignored/\n*.log\n");put(a,"base.txt","base");
 await seedV1(a.options);await open(a);await publishOnceV1(a.replica!);
 await snapshotV1(store,"a");
 await joinV1(b.options);await open(b);await shut(b);
 for(let round=0;round<40;round++){put(a,`work/${round}.txt`,`round ${round}`);await publishOnceV1(a.replica!);}
 const headsNow=async()=>{const map=new Map<string,FleetHeadV1|undefined>();for(const origin of await listOriginsV1(store))map.set(origin,await readHeadV1(store,origin));return map;};
 const joinerCursors=(await readNewestSnapshotV1(store))!.cursors;
 const small:LagSnapshotPolicyV1={...P,lagEvents:10,catchUpMinutes:60,switchSavesEvents:10,tickMilliseconds:0,electionWindowMilliseconds:0,minimumFreeBytes:0};
 const clock={now:Date.now()},published:string[]=[];
 const runner=createLagSnapshotV1({storeRoot:store,originId:"a",now:()=>clock.now,policy:small,heads:headsNow,attestations:async()=>({b:{wallMs:clock.now,cursors:joinerCursors}}),newest:async()=>(await listSnapshotsV1(store))[0],own:async()=>({sync:true,behindEvents:0,freeBytes:null}),
  publish:async(signal,progress)=>{progress(0,1);const made=await snapshotV1(store,"a",signal);progress(1,1);published.push(made?.file??"");return made===undefined?undefined:{file:made.file,entries:made.entries};},say:()=>{}});
 const before=(await listSnapshotsV1(store)).length;
 expect(await runner.tick()).toBe("publishing");await settled(300);
 expect(runner.joiners()).toMatchObject([{origin:"b",verdict:"publish"}]);
 expect((await listSnapshotsV1(store)).length,"a fresh snapshot exists").toBeGreaterThan(before);
 b.options={...b.options,compaction:{automatic:true,snapshotEvents:1000,safetyHours:3,staleHours:12,catchUpEvents:10}};
 const reopened=await open(b);
 const rows:string[]=[];reopened.say=(event:{event:string;stage?:string})=>{rows.push(`${event.event}:${event.stage??""}`);};
 await followOnceV1(reopened);
 expect(rows.includes("progress:jump"),rows.join()).toBe(true);
 for(let round=0;round<40;round+=7)expect(existsSync(join(b.options.worktree,`work/${round}.txt`)),`work/${round}.txt`).toBe(true);
 const after=lagVerdictV1({behindEvents:0,ratePerMinute:null,newestSavesEvents:null},small);expect(after).toBe("ok");
 await shut(a);await shut(b);
},120_000);
