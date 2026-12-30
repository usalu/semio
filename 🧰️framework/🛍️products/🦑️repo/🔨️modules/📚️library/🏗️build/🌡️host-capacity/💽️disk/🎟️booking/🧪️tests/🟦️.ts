/** 🧪️ Contract: heavy builds of one volume book their disk need beside their memory. The second of two builds that do not fit together waits until the first has ended, a nested build shares the booking around it, a build that already holds memory never waits, and a cancelled wait leaves no row behind. */
import {afterAll,expect,test} from "bun:test";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readHostCapacityPolicyV1,type HostSampleV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import {liveDiskReservationsV1,readDiskGrowthHistoryV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/💽️disk-reservations/🟦️.ts";
import {renderRepoErrorV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts";
import buildPolicy from "../../../../🔣️policy.json" with {type:"json"};
import {createCasGuardV1,resetCasGuardsV1} from "../../../../🗄️cas/🚦️guard/🟦️.ts";
import {withBuildCapacityV1} from "../../../🟦️.ts";
import {DISK_BOOKING_POLICY_V1,bookBuildDiskV1,diskBookingStartsV1,diskBookingKeyV1,diskBookingVerdictV1,type DiskBookingInputV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import cases from "./🔣️.json" with {type:"json"};
import verdicts from "./🔣️verdicts.json" with {type:"json"};

const GIB=1024**3,roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"disk-book-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const WAITING={...DISK_BOOKING_POLICY_V1,waiting:"wait" as const};
const machine=(freeGiB:number)=>{
 const state={free:freeGiB*GIB,now:1_000_000,lines:[] as string[],directory:fresh(),onSleep:()=>{}};
 const book=(over:Partial<DiskBookingInputV1>={})=>{state.now++;return bookBuildDiskV1({environment:{},capacityDirectory:state.directory,workspace:"/w",operation:"cargo",configuration:"prototype",args:["cargo","build","-p","a"],targets:[],expectedBytes:4*GIB,measure:()=>({partition:"/vol",totalBytes:228*GIB,freeBytes:state.free}),hardBytes:()=>13*GIB,consumers:async()=>"/c (9 GiB): `repo cache gc`",sleep:async milliseconds=>{state.now+=milliseconds;state.onSleep();},now:()=>state.now,write:line=>{state.lines.push(line);},language:"en",policy:WAITING,...over})!;};
 return Object.assign(state,{book,rows:()=>liveDiskReservationsV1(state.directory,state.now)});
};

test("whether a build starts equals the fixtures and the same rule in SQLite",()=>{
 const db=new Database(":memory:"),valid=new Ajv({strict:false}).compile(schema.definitions.Case);
 for(const row of cases){
  expect(valid(row),row.name).toBe(true);
  const oracle=(db.query("select (?1 or ?2=0 or ?3-?2-?4-?5>=0) as starts").get(row.holdsCapacity?1:0,row.aheadGiB,row.freeGiB,row.hardGiB,row.needGiB) as {starts:number}).starts===1;
  expect(oracle,row.name).toBe(row.starts);
  expect(diskBookingStartsV1({freeBytes:row.freeGiB*GIB,hardBytes:row.hardGiB*GIB,needBytes:row.needGiB*GIB,aheadBytes:row.aheadGiB*GIB,holdsCapacity:row.holdsCapacity}),row.name).toBe(row.starts);
 }
 db.close();
});

test("the second of two builds that do not fit together waits, with a line in each language, until the first has ended",async()=>{
 for(const [language,text] of [["en","waiting for them"],["de","wird auf sie gewartet"]] as const){
  const host=machine(30),first=host.book({expectedBytes:12*GIB});await first.wait();first.start();
  const second=host.book({expectedBytes:12*GIB,args:["cargo","build","-p","b"],language});let looks=0;
  host.onSleep=()=>{if(++looks===8){host.free-=2*GIB;first.release(true);}};
  await second.wait();
  expect(looks).toBe(8);expect(host.lines[0]).toContain(text);expect(host.lines.length).toBe(3);second.release(true);expect(host.rows()).toEqual([]);
 }
});

test("as shipped a build never waits: it says that it would have, in each language, and the record notes it",async()=>{
 const valid=new Ajv({strict:false}).compile(schema.definitions.Record);
 for(const [language,text] of [["en","would have waited"],["de","hätte gewartet"]] as const){
  const host=machine(30);host.onSleep=()=>{throw Error("waited");};
  const first=host.book({expectedBytes:12*GIB,policy:DISK_BOOKING_POLICY_V1});await first.wait();first.start();
  const second=host.book({expectedBytes:12*GIB,policy:DISK_BOOKING_POLICY_V1,language});await second.wait();
  expect(host.lines.length).toBe(1);expect(host.lines[0]).toContain(text);
  second.start();second.release(true);first.release(true);expect(host.rows()).toEqual([]);
  const last=JSON.parse(readFileSync(join(host.directory,"disk-reservations",DISK_BOOKING_POLICY_V1.recordFile),"utf8").trim().split("\n").at(-1)!);
  expect(valid(last)).toBe(true);expect(last).toMatchObject({verdict:"wait",mode:"warn",needBytes:12*GIB,succeeded:true});
 }
});

test("a lone build and two builds that fit together start at once",async()=>{
 const host=machine(60),looked=()=>{throw Error("waited");};host.onSleep=looked;
 const first=host.book({expectedBytes:12*GIB});await first.wait();first.start();const second=host.book({expectedBytes:12*GIB});await second.wait();first.release(true);second.release(true);
 const tight=machine(3);tight.onSleep=looked;const lone=tight.book();await lone.wait();lone.release(true);expect(tight.lines).toEqual([]);
});

test("a nested build shares the booking around it and one that holds memory never waits",async()=>{
 const host=machine(20);host.onSleep=()=>{throw Error("waited");};
 const outer=host.book({expectedBytes:12*GIB});await outer.wait();outer.start();
 const nested=host.book({environment:outer.environment,expectedBytes:12*GIB});await nested.wait();nested.start();expect(host.rows().length).toBe(1);nested.release(true);expect(host.rows().length).toBe(1);
 const holder=host.book({environment:{SEMIO_HOST_CAPACITY_GRANT:"g"},expectedBytes:12*GIB});await holder.wait();expect(host.rows().length).toBe(2);holder.release(true);outer.release(true);expect(host.rows()).toEqual([]);
});

test("a build learns what its target wrote, never books less than expected, and a named need wins and teaches nothing",async()=>{
 const host=machine(100),key=diskBookingKeyV1({operation:"cargo",configuration:"prototype",args:["cargo","build","-p","a"],targets:[],workspace:"/w"});
 const first=host.book();expect(first.needBytes).toBe(4*GIB);first.start();host.free-=20*GIB;first.release(true);
 expect(readDiskGrowthHistoryV1(host.directory,key)).toEqual([20*GIB]);
 const again=host.book();expect(again.needBytes).toBe(23*GIB);again.start();host.free-=GIB;again.release(true);
 const named=host.book({environment:{SEMIO_BUILD_EXPECTED_DISK_BYTES:"5"},expectedBytes:5});expect(named.needBytes).toBe(5);named.start();host.free-=GIB;named.release(true);
 expect(readDiskGrowthHistoryV1(host.directory,key)).toEqual([20*GIB,GIB]);
 const release=host.book({configuration:"release"});expect(release.needBytes).toBe(4*GIB);release.release(false);
 const small=machine(100),tiny=small.book();tiny.start();small.free-=1024;tiny.release(true);const next=small.book();expect(next.needBytes).toBe(4*GIB);expect(small.rows()[0]!.projectedBytes).toBe(4*GIB);next.release(true);
});

test("the verdict equals the fixtures and the same rule in SQLite, and the shipped policy only warns",()=>{
 const db=new Database(":memory:"),ajv=new Ajv({strict:false}),valid=ajv.compile(schema.definitions.VerdictCase);
 expect(ajv.compile(schema.definitions.Policy)(DISK_BOOKING_POLICY_V1)).toBe(true);expect([DISK_BOOKING_POLICY_V1.waiting,DISK_BOOKING_POLICY_V1.refusal]).toEqual(["warn","warn"]);
 for(const row of verdicts){
  expect(valid(row),row.name).toBe(true);
  const oracle=db.query("with s as (select count(*) n,min(value) m from json_each(?1)) select case when n>=2 and ?2-m<?3 then 'refuse' when ?2-?4<?3 then 'warn' else 'admit' end verdict,case when n>=2 and ?2-m<?3 then m else ?4 end need from s").get(JSON.stringify(row.samplesGiB),row.freeGiB,row.keepGiB,row.guessGiB) as {verdict:string;need:number};
  expect(oracle,row.name).toEqual({verdict:row.verdict,need:row.needGiB});
  expect(diskBookingVerdictV1({freeBytes:row.freeGiB*GIB,keepFreeBytes:row.keepGiB*GIB,samples:row.samplesGiB.map(value=>value*GIB),guessBytes:row.guessGiB*GIB,minimumSamples:2}),row.name).toEqual({verdict:row.verdict as "warn",needBytes:row.needGiB*GIB});
 }
 db.close();
});

test("a certain shortage only warns at first and records what the build wrote, and refuses once the policy says so, in both languages, unless the need is named",async()=>{
 const host=machine(100),valid=new Ajv({strict:false}).compile(schema.definitions.Record);
 const run=(gib:number,succeeded=true)=>{const build=host.book();build.start();host.free-=gib*GIB;build.release(succeeded);host.free=100*GIB;};
 run(24);run(0,false);host.free=25*GIB;const early=host.book();await early.judge();early.release(false);expect(host.lines.at(-1)).toContain("estimate");expect(host.lines.at(-1)).not.toContain("disk-booking.");
 host.free=100*GIB;run(23);host.free=25*GIB;
 const build=host.book();await build.judge();const said=host.lines.at(-1)!;
 for(const part of ["warning only","at least","2 successful","`repo cache gc`","SEMIO_BUILD_EXPECTED_DISK_BYTES=0"])expect(said).toContain(part.replace("2 successful","last 2 successful"));
 build.start();host.free-=2*GIB;build.release(true);
 const last=JSON.parse(readFileSync(join(host.directory,"disk-reservations",DISK_BOOKING_POLICY_V1.recordFile),"utf8").trim().split("\n").at(-1)!);
 expect(valid(last)).toBe(true);expect(last).toMatchObject({verdict:"refuse",mode:"warn",needBytes:23*GIB,samples:2,grownBytes:2*GIB,succeeded:true});
 const strict=machine(100),policy={...DISK_BOOKING_POLICY_V1,refusal:"refuse" as const};
 for(const gib of [24,23]){const once=strict.book({policy});once.start();strict.free=(100-gib)*GIB;once.release(true);strict.free=100*GIB;}
 strict.free=25*GIB;
 const refused=strict.book({policy}),error=await refused.judge().then(()=>undefined,reason=>reason);refused.release(false);
 expect(renderRepoErrorV1(error,"en")).toContain("writes at least");expect(renderRepoErrorV1(error,"de")).toContain("schreibt mindestens");expect(strict.rows()).toEqual([]);
 const named=strict.book({policy,environment:{SEMIO_BUILD_EXPECTED_DISK_BYTES:"0"},expectedBytes:0});await named.judge();named.release(true);
 const nested=strict.book({policy,environment:{SEMIO_HOST_CAPACITY_GRANT:"g"}});await nested.judge();nested.release(false);
});

test("no build waits longer than the maximum and it says so when it starts",async()=>{
 const host=machine(20),first=host.book({expectedBytes:12*GIB});first.start();
 const second=host.book({expectedBytes:12*GIB,policy:{...WAITING,maximumWaitMilliseconds:9000}}),began=host.now;await second.wait();
 expect(host.now-began).toBe(9000);expect(host.lines.at(-1)).toContain("the most a build waits");second.release(false);first.release(false);
});

const LEDGER="disk-reservations",FAULTS:readonly(readonly[string,(ledger:string)=>void,boolean])[]=[
 ["damaged entries and a damaged history",ledger=>{mkdirSync(ledger,{recursive:true});writeFileSync(join(ledger,"torn.json"),"{\"id\":");writeFileSync(join(ledger,"other.json"),"[]");writeFileSync(join(ledger,"left.json.77.tmp"),"");writeFileSync(join(ledger,"disk-growth-net.json"),"\u0000\u0000");},true],
 ["a folder in the place of the history",ledger=>{mkdirSync(join(ledger,"disk-growth-net.json"),{recursive:true});},true],
 ["a file in the place of the ledger",ledger=>{writeFileSync(ledger,"");},false],
 ["no permission to write",ledger=>{mkdirSync(ledger);chmodSync(ledger,0o500);},false],
];
const permissions=process.platform!=="win32"&&process.getuid?.()!==0;

test("a ledger that is damaged or not writable never stops a build: it is booked or one line says why not",async()=>{
 for(const [name,damage,booked] of FAULTS){
  if(name.startsWith("no permission")&&!permissions)continue;
  const host=machine(30);damage(join(host.directory,LEDGER));
  try{
   const build=host.book({policy:DISK_BOOKING_POLICY_V1}) as ReturnType<typeof bookBuildDiskV1>;
   expect(build!==undefined,name).toBe(booked);await build?.wait();await build?.judge();build?.start();build?.release(true);
   expect(host.lines.filter(line=>line.includes("not booked")).length,name).toBe(booked?0:1);
   expect(host.lines.join(),name).not.toContain("disk-booking.");
  }finally{if(existsSync(join(host.directory,LEDGER)))chmodSync(join(host.directory,LEDGER),0o700);}
 }
});

test.skipIf(!permissions)("a permission lost while the build runs costs one line at its end, not the build",async()=>{
 const host=machine(30),build=host.book({language:"de"});build.start();chmodSync(join(host.directory,LEDGER),0o500);
 try{expect(()=>{build.release(true);}).not.toThrow();expect(host.lines.filter(line=>line.includes("nicht gebucht"))).toHaveLength(1);}finally{chmodSync(join(host.directory,LEDGER),0o700);}
});

test.skipIf(process.platform==="win32")("a disk that takes no more bytes books nothing and the build goes on",()=>{
 const directory=fresh(),script=join(directory,"build.ts");
 writeFileSync(script,`import {bookBuildDiskV1} from ${JSON.stringify(join(import.meta.dir,"..","🟦️.ts"))};const lines=[];const build=bookBuildDiskV1({environment:{},capacityDirectory:${JSON.stringify(directory)},workspace:"/w",operation:"cargo",configuration:"prototype",args:["cargo","build"],targets:[],expectedBytes:1,measure:()=>({partition:"/vol",totalBytes:9e11,freeBytes:0}),hardBytes:()=>0,consumers:async()=>"",sleep:async()=>{},now:Date.now,write:line=>{lines.push(line);},language:"en"});await build?.wait();await build?.judge();build?.start();build?.release(true);console.log(JSON.stringify({booked:build!==undefined,lines}));`);
 const run=spawnSync("/bin/sh",["-c",'trap "" XFSZ; ulimit -f 0; exec "$0" "$1"',process.execPath,script],{encoding:"utf8",timeout:60000}),said=JSON.parse(run.stdout||"{}");
 expect(said.booked,run.stderr).toBe(false);expect(said.lines).toHaveLength(1);expect(said.lines[0]).toMatch(/not booked \((EFBIG|ENOSPC)\)/u);
});

test("nothing keeps a build waiting: an entry of a living process that never ends, and a question about the disk that is never answered",async()=>{
 const host=machine(5),stuck=host.book({expectedBytes:200*GIB});stuck.start();
 const build=host.book({expectedBytes:40*GIB,policy:{...DISK_BOOKING_POLICY_V1,consumerMilliseconds:200},consumers:()=>new Promise<string>(()=>{})}),began=performance.now();
 await build.wait();await build.judge();expect(performance.now()-began).toBeLessThan(2000);expect(DISK_BOOKING_POLICY_V1.consumerMilliseconds).toBeLessThanOrEqual(2000);
 expect(host.lines.some(line=>line.includes("estimate"))).toBe(true);build.release(false);stuck.release(false);
});

test("a cancelled wait ends at once and an unmeasurable volume books nothing",async()=>{
 const host=machine(20),stop=new AbortController(),first=host.book({expectedBytes:12*GIB});first.start();
 const second=host.book({expectedBytes:12*GIB,signal:stop.signal});host.onSleep=()=>stop.abort(Error("stop"));
 expect(await second.wait().then(()=>undefined,reason=>(reason as Error).message)).toBe("stop");second.release(true);first.release(true);expect(host.rows()).toEqual([]);
 expect(bookBuildDiskV1({environment:{},capacityDirectory:host.directory,workspace:"/w",operation:"cargo",configuration:"prototype",args:[],targets:[],expectedBytes:1,measure:()=>undefined,hardBytes:()=>0,consumers:async()=>"",sleep:async()=>{},now:Date.now,write:()=>{},language:"de"})).toBeUndefined();
});

test("the admission books before it asks for memory, hands the booking to nested commands and gives it back",async()=>{
 resetCasGuardsV1();
 const root=fresh(),directory=fresh(),environment:Record<string,string|undefined>={SEMIO_CAS_ROOT:join(root,"cas"),HOME:root,SEMIO_LANGUAGE:"en",LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory,SEMIO_BUILD_EXPECTED_DISK_BYTES:String(12*GIB)};
 const policy=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0}});
 const sample=async()=>({host:{version:1,atMs:Date.now(),platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes:14000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null} as HostSampleV1,swappedOutMegabytes:0});
 const free=100*GIB;let sleeps=0;const partition=()=>({partition:"/vol",totalBytes:228*GIB,freeBytes:free}),guard=createCasGuardV1({root:environment.SEMIO_CAS_ROOT!,partition,usage:async()=>0,collect:async()=>{throw Error("collected");}});
 const first=bookBuildDiskV1({environment:{},capacityDirectory:directory,workspace:root,operation:"cargo",configuration:"prototype",args:["cargo","build"],targets:[],expectedBytes:80*GIB,measure:partition,hardBytes:()=>0,consumers:async()=>"",sleep:async()=>{},now:Date.now,write:()=>{},language:"en"})!;first.start();
 const disk={guard,partition,mount:()=>"/vol",workspace:root,watermark:{state:()=>null,override:()=>({}),sleep:async()=>{if(++sleeps===3)first.release(true);}}};
 let inside:string|undefined,rows=0;const said:string[]=[];
 await withBuildCapacityV1(["run","@x/y:wasm","--parallel=2"],environment as NodeJS.ProcessEnv,async()=>{inside=environment.SEMIO_HOST_CAPACITY_DISK_RESERVATION;rows=liveDiskReservationsV1(directory,Date.now()).filter(row=>row.id===inside&&row.startedMs!==undefined).length;},{directory,policy,strip:args=>args,tool:"bazel",write:line=>{said.push(line);},sample,observe:async()=>500,disk});
 first.release(true);
 expect(sleeps).toBe(0);expect(said.some(line=>line.includes("would have waited"))).toBe(true);expect(rows).toBe(1);expect(environment.SEMIO_HOST_CAPACITY_DISK_RESERVATION).toBeUndefined();expect(liveDiskReservationsV1(directory,Date.now())).toEqual([]);
});

test("the admission runs its build to the end over every fault of the ledger and says each once",async()=>{
 for(const [name,damage,booked] of FAULTS){
  if(name.startsWith("no permission")&&!permissions)continue;
  resetCasGuardsV1();
  const root=fresh(),directory=fresh(),environment:Record<string,string|undefined>={SEMIO_CAS_ROOT:join(root,"cas"),HOME:root,SEMIO_LANGUAGE:"en",LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory},said:string[]=[];
  const policy=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0}});
  const sample=async()=>({host:{version:1,atMs:Date.now(),platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes:14000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null} as HostSampleV1,swappedOutMegabytes:0});
  const partition=()=>({partition:"/vol",totalBytes:228*GIB,freeBytes:200*GIB}),guard=createCasGuardV1({root:environment.SEMIO_CAS_ROOT!,partition,usage:async()=>0,collect:async()=>{throw Error("collected");}});
  damage(join(directory,LEDGER));
  try{
   const answer=await withBuildCapacityV1(["run","@x/y:wasm","--parallel=2"],environment as NodeJS.ProcessEnv,async()=>"built",{directory,policy,strip:args=>args,tool:"bazel",write:line=>{said.push(line);},sample,observe:async()=>500,disk:{guard,partition,mount:()=>"/vol",workspace:root,watermark:{state:()=>null,override:()=>({}),sleep:async()=>{}}}});
   expect(answer,name).toBe("built");expect(said.filter(line=>line.includes("not booked")).length,name).toBe(booked?0:1);
  }finally{chmodSync(join(directory,LEDGER),0o700);}
 }
});
