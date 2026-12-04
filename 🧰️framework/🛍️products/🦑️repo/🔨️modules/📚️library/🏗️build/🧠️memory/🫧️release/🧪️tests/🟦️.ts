import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{spawnSync}from"node:child_process";
import{join}from"node:path";
import{MEMORY_RELEASE_POLICY_V1,createMemoryReleaseV1,memoryReleaseDecisionV1,memoryReleaseFruitfulV1,releaseResidentMemoryV1}from"../🟨️.mjs";
import fixture from"./🔣️.json"with{type:"json"};

/** 🫧️ Contract: between owners the release runs on a resident bloat or on an external share (whatever the resident memory says), at a settle round end and before a seal whenever the footprint is large, at most once per interval that doubles after a fruitless release, never when switched off; every release says what it freed.
 * @see ../🟨️.mjs */
const MiB=1048576,policy=MEMORY_RELEASE_POLICY_V1,base={residentBytes:3000*MiB,heapBytes:800*MiB,externalBytes:500*MiB,nowMilliseconds:100000};
const oracle=(mode:string,rows:unknown)=>{const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),mode,JSON.stringify(rows)],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout) as unknown[];};
const input=(row:Record<string,unknown>)=>{const{name:_name,disabled,lastAtMilliseconds,...rest}=row;return{...rest,...(lastAtMilliseconds===null?{}:{lastAtMilliseconds}),environment:disabled?{[policy.disableEnvironment]:policy.disabledValue}:{}} as never;};

test("the decision equals the independent oracle on the named and 100 seeded cases, and names the reason",()=>{
 const expected=oracle("decide",fixture.decide);
 fixture.decide.forEach((row,index)=>expect(memoryReleaseDecisionV1(input(row))??null,row.name).toBe(expected[index] as never));
 expect(expected.filter(reason=>reason==="resident").length).toBeGreaterThan(3);
 expect(expected.filter(reason=>reason==="external").length).toBeGreaterThan(3);
 expect(expected.filter(reason=>reason==="settled").length).toBeGreaterThan(3);
 expect(expected.filter(reason=>reason===null).length).toBeGreaterThan(10);
});

test("a release is fruitful when the footprint or the resident memory fell by the declared share, equal to the oracle",()=>{
 const expected=oracle("fruitful",fixture.fruitful);
 fixture.fruitful.forEach((row,index)=>expect(memoryReleaseFruitfulV1(row),row.name).toBe(expected[index] as never));
});

test("the resident rule keeps its declared edges: share, minimum, interval, switch and unreadable numbers",()=>{
 expect(memoryReleaseDecisionV1(base)).toBe("resident");
 expect(memoryReleaseDecisionV1({...base,residentBytes:1900*MiB})).toBeUndefined();
 expect(memoryReleaseDecisionV1({...base,residentBytes:1951*MiB})).toBe("resident");
 expect(memoryReleaseDecisionV1({...base,residentBytes:(policy.minimumResidentMegabytes-1)*MiB,heapBytes:10*MiB,externalBytes:10*MiB})).toBeUndefined();
 expect(memoryReleaseDecisionV1({...base,lastAtMilliseconds:base.nowMilliseconds-policy.minimumIntervalMilliseconds+1})).toBeUndefined();
 expect(memoryReleaseDecisionV1({...base,lastAtMilliseconds:base.nowMilliseconds-policy.minimumIntervalMilliseconds})).toBe("resident");
 expect(memoryReleaseDecisionV1({...base,environment:{[policy.disableEnvironment]:policy.disabledValue}})).toBeUndefined();
 expect(memoryReleaseDecisionV1({...base,heapBytes:Number.NaN})).toBeUndefined();
});

test("a swapped-out process with a large external share is released although its resident memory is small",()=>{
 const swapped={residentBytes:1000*MiB,heapBytes:2500*MiB,externalBytes:1600*MiB,nowMilliseconds:100000};
 expect(memoryReleaseDecisionV1(swapped)).toBe("external");
 expect(memoryReleaseDecisionV1({...swapped,externalBytes:400*MiB})).toBeUndefined();
});

test("one release collects, shrinks and reports its pause",()=>{
 const calls:string[]=[];let clock=0;
 const done=releaseResidentMemoryV1({collect:()=>{calls.push("collect");clock+=40;},shrink:()=>{calls.push("shrink");clock+=10;},clock:()=>clock});
 expect(calls).toEqual(["collect","shrink"]);expect(done.pauseMilliseconds).toBe(50);
});

test("the release cooldown counts from completion even when collection outlasts it",()=>{
 const database=new Database(":memory:");
 try{
  const allowed=database.query("SELECT ?1 >= ?2 + ?3 + ?4");
  for(const row of fixture.cooldown){
   const settled=row.mode==="settled",interval=settled?policy.settledMinimumIntervalMilliseconds:policy.minimumIntervalMilliseconds;
   let clock=row.startMilliseconds,external=900*MiB;
   const release=createMemoryReleaseV1({usage:()=>({rss:3000*MiB,heapUsed:800*MiB,external}),now:()=>clock,release:()=>{clock+=row.pauseMilliseconds;external=100*MiB;return{pauseMilliseconds:row.pauseMilliseconds};}});
   const attempt=settled?release.settled:release.between;
   expect(attempt()?.pauseMilliseconds).toBe(row.pauseMilliseconds);
   const completed=clock;
   external=900*MiB;
   for(const elapsed of [0,interval-1,interval]){
    clock=completed+elapsed;
    const expected=Boolean(allowed.values(clock,row.startMilliseconds,row.pauseMilliseconds,interval)[0]?.[0]);
    expect(attempt()!==undefined,`${row.mode} after ${elapsed} ms`).toBe(expected);
   }
  }
 }finally{database.close();}
});

test("between owners the release runs once per interval while the process stays bloated and says what it freed",()=>{
 let clock=0,rss=3000*MiB,external=500*MiB;const rows:unknown[]=[],ran:number[]=[];
 const release=createMemoryReleaseV1({usage:()=>({rss,heapUsed:800*MiB,external}),now:()=>clock,release:()=>{ran.push(clock);rss=1500*MiB;external=100*MiB;return{pauseMilliseconds:120};},report:row=>rows.push(row)});
 expect(release.between()).toEqual({reason:"resident",residentMegabytes:3000,heapMegabytes:800,externalMegabytes:500,pauseMilliseconds:120,footprintAfterMegabytes:900,freedMegabytes:400});
 clock+=1000;rss=3000*MiB;external=500*MiB;expect(release.between()).toBeUndefined();
 clock=policy.minimumIntervalMilliseconds;expect(release.between()).toBeDefined();
 clock+=policy.minimumIntervalMilliseconds;rss=1000*MiB;external=100*MiB;expect(release.between()).toBeUndefined();
 expect(ran.length).toBe(2);expect(rows.length).toBe(2);expect(release.stats()).toEqual({releases:2,pausedMilliseconds:240,freedMegabytes:800,fruitless:0});
});

test("a release that frees nothing doubles the interval up to the declared limit and a useful one resets it",()=>{
 let clock=0,useful=false,external=1600*MiB;const ran:number[]=[],interval=policy.minimumIntervalMilliseconds;
 const release=createMemoryReleaseV1({usage:()=>({rss:1000*MiB,heapUsed:2500*MiB,external}),now:()=>clock,release:()=>{ran.push(clock);if(useful)external=100*MiB;return{pauseMilliseconds:1};}});
 expect(release.between()?.reason).toBe("external");
 clock=interval;expect(release.between()).toBeUndefined();
 clock=2*interval;expect(release.between()).toBeDefined();
 clock+=3*interval;expect(release.between()).toBeUndefined();
 clock+=interval;expect(release.between()).toBeDefined();
 for(let step=0;step<3;step++){clock+=2**policy.backoffLimit*interval-1;expect(release.between()).toBeUndefined();clock+=1;expect(release.between()).toBeDefined();}
 expect(release.stats().fruitless).toBe(6);
 clock+=2**policy.backoffLimit*interval;useful=true;expect(release.between()?.freedMegabytes).toBe(1500);
 expect(release.stats().fruitless).toBe(0);
 external=1600*MiB;clock+=interval;expect(release.between()?.reason).toBe("external");
});

test("at a settle round end and before a seal the release runs whenever the footprint is large, ignores the backoff and keeps its own short interval",()=>{
 let clock=0,heap=2000*MiB;const rows:unknown[]=[];
 const release=createMemoryReleaseV1({usage:()=>({rss:500*MiB,heapUsed:heap,external:100*MiB}),now:()=>clock,release:()=>{heap=600*MiB;return{pauseMilliseconds:7};},report:row=>rows.push(row)});
 expect(release.settled()).toEqual({reason:"settled",residentMegabytes:500,heapMegabytes:2000,externalMegabytes:100,pauseMilliseconds:7,footprintAfterMegabytes:700,freedMegabytes:1400});
 clock=policy.settledMinimumIntervalMilliseconds-1;heap=2000*MiB;expect(release.settled()).toBeUndefined();
 clock=policy.settledMinimumIntervalMilliseconds;heap=300*MiB;expect(release.settled()).toBeUndefined();
 heap=2000*MiB;expect(release.settled()?.reason).toBe("settled");
 expect(rows.length).toBe(2);
});

test("the settled and the between call do not release a process that is switched off",()=>{
 const release=createMemoryReleaseV1({usage:()=>({rss:5000*MiB,heapUsed:2000*MiB,external:2000*MiB}),now:()=>0,environment:{[policy.disableEnvironment]:policy.disabledValue},release:()=>{throw Error("must not run");}});
 expect(release.between()).toBeUndefined();expect(release.settled()).toBeUndefined();expect(release.stats().releases).toBe(0);
});
