/** 🎯️ Contract: the capacity ask of a graph read is its measured peak plus margin, but never more than the host can ever grant (the reach: total minus floor minus other programs); a host that can give less than the read last peaked at gets a smaller ask and the read runs inside that grant (its farm width follows the grant) instead of the gate refusing a request that can never be admitted. The arithmetic is checked by an independent Python model.
 * @see ../../⏱️backoff/🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{testPythonV1}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import{planFarmWorkersV1,PLAN_STAGE_POLICY_V1}from"../../../../🧠️memory/🪜️plan-stage/🟨️.mjs";
import{readSizeMegabytesV1,readSizingPolicyV1}from"../../⏱️backoff/🟦️.ts";
import{runWantedServerV1,serveStateFileV1,wantedServerPolicyV1,type WantedInferV1}from"../../🛠️server/🟦️.ts";
import{readGraphReadRefusalV1}from"../../../../🌐️remote-execution/🛰️sidecar/🕸️graph/🔭️read/🟦️.ts";
import type{GraphFleetClientV1}from"../../../🛰️exchange/🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const killed:WantedInferV1={ok:false,status:137,seconds:90,generation:null,detail:"killed",cause:"memory-kill",peakMegabytes:17328};
const rows=[[17328,undefined],[17328,14304],[17328,11547],[17328,20000],[17328,1000],[17328,0],[5000,3000],[5000,9000],[1700,12000]] as const;

test("the ask never exceeds the reach of the host, is rounded down to the step and keeps the declared minimum",()=>{
 expect(readSizeMegabytesV1(17328)).toBe(19200);
 expect(readSizeMegabytesV1(17328,undefined,14304)).toBe(14080);
 expect(readSizeMegabytesV1(17328,undefined,1000)).toBe(readSizingPolicyV1.minimumMegabytes);
 expect(readSizeMegabytesV1(0,undefined,14304)).toBeUndefined();
 const python=testPythonV1();expect(python,"python3 is required for the independent model").toBeTruthy();
 const model=`import json,sys\nm,s,r,x=${readSizingPolicyV1.marginBasisPoints},${readSizingPolicyV1.minimumMegabytes},${readSizingPolicyV1.roundMegabytes},${readSizingPolicyV1.maximumMegabytes}\nout=[]\nfor p,reach in json.loads(sys.argv[1]):\n raised=-((-p*m)//10000);sized=max(s,min(x,-((-raised)//r)*r))\n out.append(sized if reach is None else min(sized,max(s,(reach//r)*r)))\nprint(json.dumps(out))`;
 const ran=Bun.spawnSync([python!,"-I","-c",model,JSON.stringify(rows.map(row=>[row[0],row[1]??null]))]);expect(ran.exitCode,ran.stderr.toString()).toBe(0);
 expect(JSON.parse(ran.stdout.toString())).toEqual(rows.map(row=>readSizeMegabytesV1(row[0],undefined,row[1])));
});

test("a smaller ask gives a narrower farm, never none, so the read progresses inside any grant above the floor",()=>{
 const width=(ask:number)=>planFarmWorkersV1({workerMegabytes:1500,environment:{[PLAN_STAGE_POLICY_V1.grantEnvironment]:String(ask)},hostMegabytes:32768,kind:"project-farm",availableMegabytes:PLAN_STAGE_POLICY_V1.availableFloorMegabytes});
 const widths=[19200,14080,9000,6000,3000].map(width);
 for(let at=1;at<widths.length;at++)expect(widths[at]!).toBeLessThanOrEqual(widths[at-1]!);
 expect(widths[0]!).toBeGreaterThan(widths[3]!);expect(Math.min(...widths.slice(0,3))).toBeGreaterThanOrEqual(1);
});

test("the server asks the gate for the reach of the host, not for the peak the host cannot grant",async()=>{
 const asked:(number|undefined)[]=[];let round=0;
 await runWantedServerV1({client:{} as GraphFleetClientV1,owner:"g1-server",platform:"darwin-arm64",language:"en",steerDirectory:(()=>{const path=mkdtempSync(join(tmpdir(),"wanted-reach-"));scratch.push(path);return path;})(),requesters:async()=>[],headroom:async()=>({freeMegabytes:60000,pressure:"normal" as const,reachMegabytes:14304}),mayServe:async()=>false,quietMilliseconds:async()=>10**9,signal:new AbortController().signal,say:()=>{},now:()=>1_000_000+round*2_400_000,sleep:async()=>{round++;},rounds:12,infer:async(_reason,_signal,_published,megabytes)=>{asked.push(megabytes);return killed;}});
 expect(asked.length).toBeGreaterThan(1);expect(asked[0]).toBeUndefined();
 for(const megabytes of asked.slice(1))expect(megabytes).toBe(14080);
});

test("a refusal that carries the grantable megabytes is followed at once by an ask of that size, without a backoff",async()=>{
 const asked:(number|undefined)[]=[],lines:string[]=[];let round=0;
 await runWantedServerV1({client:{} as GraphFleetClientV1,owner:"g1-server",platform:"darwin-arm64",language:"en",steerDirectory:(()=>{const path=mkdtempSync(join(tmpdir(),"wanted-grantable-"));scratch.push(path);return path;})(),requesters:async()=>[],headroom:async()=>({freeMegabytes:60000,pressure:"normal" as const}),mayServe:async()=>false,quietMilliseconds:async()=>10**9,signal:new AbortController().signal,say:line=>lines.push(line),now:()=>1_000_000+round*600_000,sleep:async()=>{round++;},rounds:6,infer:async(_reason,_signal,_published,megabytes)=>{asked.push(megabytes);return asked.length===1?killed:{...killed,status:2,cause:"failed",peakMegabytes:undefined,grantableMegabytes:11872};}});
 expect(asked[0]).toBeUndefined();expect(asked[1]).toBe(19200);expect(asked[2]).toBe(11776);
 expect(lines.some(line=>line.includes("can grant 11872 MB")&&line.includes("19200")),lines.join("\n")).toBe(true);
});

test("a grantable limit learned from a refusal outlives the next headroom reading for its hold, then the reach decides again",async()=>{
 const asked:(readonly[number,number|undefined])[]=[];let round=0;const at=()=>1_000_000+round*600_000;
 await runWantedServerV1({client:{} as GraphFleetClientV1,owner:"g1-server",platform:"darwin-arm64",language:"en",steerDirectory:(()=>{const path=mkdtempSync(join(tmpdir(),"wanted-hold-"));scratch.push(path);return path;})(),requesters:async()=>[],headroom:async()=>({freeMegabytes:60000,pressure:"normal" as const,reachMegabytes:24000}),mayServe:async()=>false,quietMilliseconds:async()=>10**9,signal:new AbortController().signal,say:()=>{},now:at,sleep:async()=>{round++;},rounds:14,infer:async(_reason,_signal,_published,megabytes)=>{asked.push([at(),megabytes]);return asked.length===1?killed:asked.length===2?{...killed,status:2,cause:"failed",peakMegabytes:undefined,grantableMegabytes:11872}:{...killed,status:2,cause:"failed",peakMegabytes:undefined};}});
 expect(asked[0]![1]).toBeUndefined();expect(asked[1]![1]).toBe(19200);
 const refused=asked[1]![0],hold=wantedServerPolicyV1.grantableHoldMilliseconds,tick=600_000;
 const within=asked.slice(2).filter(([time])=>time-refused<hold-tick),after=asked.slice(2).filter(([time])=>time-refused>=hold+tick);
 expect(within.length).toBeGreaterThan(0);for(const[,megabytes]of within)expect(megabytes).toBe(11776);
 expect(after.length).toBeGreaterThan(0);for(const[,megabytes]of after)expect(megabytes).toBe(19200);
});

test("a read the warden killed never raises the next ask: the footprint at the kill is bounded by the grant that was asked",async()=>{
 const asked:(number|undefined)[]=[];let round=0;
 await runWantedServerV1({client:{} as GraphFleetClientV1,owner:"g1-server",platform:"darwin-arm64",language:"en",steerDirectory:(()=>{const path=mkdtempSync(join(tmpdir(),"wanted-kill-"));scratch.push(path);return path;})(),requesters:async()=>[],headroom:async()=>({freeMegabytes:60000,pressure:"normal" as const,reachMegabytes:24000}),mayServe:async()=>false,quietMilliseconds:async()=>10**9,signal:new AbortController().signal,say:()=>{},now:()=>1_000_000+round*2_400_000,sleep:async()=>{round++;},rounds:12,infer:async(_reason,_signal,_published,megabytes)=>{asked.push(megabytes);return asked.length===1?killed:{...killed,peakMegabytes:30000};}});
 expect(asked[0]).toBeUndefined();expect(asked[1]).toBe(19200);
 for(const megabytes of asked.slice(2))expect(megabytes).toBeLessThanOrEqual(19200);
});

test("the reach that bounds the ask is the lowest the host showed within the hold, not its best moment",async()=>{
 const asked:(readonly[number,number|undefined])[]=[];let round=0;const at=()=>1_000_000+round*600_000,reaches=[24000,24000,11000,24000,24000,24000,24000,24000,24000,24000,24000,24000];
 await runWantedServerV1({client:{} as GraphFleetClientV1,owner:"g1-server",platform:"darwin-arm64",language:"en",steerDirectory:(()=>{const path=mkdtempSync(join(tmpdir(),"wanted-low-"));scratch.push(path);return path;})(),requesters:async()=>[],headroom:async()=>({freeMegabytes:60000,pressure:"normal" as const,reachMegabytes:reaches[Math.min(round,reaches.length-1)]}),mayServe:async()=>false,quietMilliseconds:async()=>10**9,signal:new AbortController().signal,say:()=>{},now:at,sleep:async()=>{round++;},rounds:12,infer:async(_reason,_signal,_published,megabytes)=>{asked.push([at(),megabytes]);return asked.length===1?killed:{...killed,status:2,cause:"failed",peakMegabytes:undefined};}});
 const low=1_000_000+2*600_000,hold=wantedServerPolicyV1.grantableHoldMilliseconds,within=asked.slice(1).filter(([time])=>time>=low&&time<low+hold),after=asked.filter(([time])=>time>=low+hold+600_000);
 expect(within.length).toBeGreaterThan(0);for(const[,megabytes]of within)expect(megabytes).toBeLessThanOrEqual(10752);
 expect(after.length).toBeGreaterThan(0);for(const[,megabytes]of after)expect(megabytes).toBe(19200);
});

test("a peak that only a killed read recorded loses its force after its hold, so the ask falls back to no sized request",async()=>{
 const asked:(readonly[number,number|undefined])[]=[];let round=0;const at=()=>1_000_000+round*2_400_000;
 await runWantedServerV1({client:{} as GraphFleetClientV1,owner:"g1-server",platform:"darwin-arm64",language:"en",steerDirectory:(()=>{const path=mkdtempSync(join(tmpdir(),"wanted-old-"));scratch.push(path);return path;})(),requesters:async()=>[],headroom:async()=>({freeMegabytes:60000,pressure:"normal" as const,reachMegabytes:24000}),mayServe:async()=>false,quietMilliseconds:async()=>10**9,signal:new AbortController().signal,say:()=>{},now:at,sleep:async()=>{round++;},rounds:24,infer:async(_reason,_signal,_published,megabytes)=>{asked.push([at(),megabytes]);return asked.length===1?killed:{...killed,status:2,cause:"failed",peakMegabytes:undefined};}});
 const hold=wantedServerPolicyV1.killedPeakHoldMilliseconds,first=asked[0]![0];
 const young=asked.slice(1).filter(([time])=>time-first<hold-2_400_000),old=asked.slice(1).filter(([time])=>time-first>=hold+2_400_000);
 expect(young.length).toBeGreaterThan(0);for(const[,megabytes]of young)expect(megabytes).toBeDefined();
 expect(old.length).toBeGreaterThan(0);for(const[,megabytes]of old)expect(megabytes).toBeUndefined();
});

test("a finished read replaces the peak of a killed one, also downwards",async()=>{
 const asked:(readonly[number,number|undefined])[]=[];let round=0;const at=()=>1_000_000+round*2_400_000;
 await runWantedServerV1({client:{} as GraphFleetClientV1,owner:"g1-server",platform:"darwin-arm64",language:"en",steerDirectory:(()=>{const path=mkdtempSync(join(tmpdir(),"wanted-down-"));scratch.push(path);return path;})(),requesters:async()=>[],headroom:async()=>({freeMegabytes:60000,pressure:"normal" as const,reachMegabytes:24000}),mayServe:async()=>false,quietMilliseconds:async()=>10**9,signal:new AbortController().signal,say:()=>{},now:at,sleep:async()=>{round++;},rounds:6,infer:async(_reason,_signal,_published,megabytes)=>{asked.push([at(),megabytes]);return asked.length===1?killed:{ok:true,status:0,seconds:5,generation:1,detail:"refresh",peakMegabytes:1700};}});
 expect(asked[1]![1]).toBe(19200);
 for(const[,megabytes]of asked.slice(2))expect(megabytes).toBe(readSizeMegabytesV1(1700,undefined,24000));
});

test("a state file of the former format (no peakKilledAtMs) is not loaded and the server starts fresh with no sized ask",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"wanted-former-"));scratch.push(directory);const file=join(directory,"serve-state.json");
 writeFileSync(file,JSON.stringify({version:1,owner:"g1-server",platform:"darwin-arm64",savedMs:1,held:[],told:[],reading:"none",backoff:[{reason:"failed",failures:7,untilMs:Number.MAX_SAFE_INTEGER}],peakMegabytes:17328}));
 const store=serveStateFileV1(file);expect(store.load()).toBeUndefined();
 const asked:(number|undefined)[]=[];let round=0;
 await runWantedServerV1({client:{} as GraphFleetClientV1,owner:"g1-server",platform:"darwin-arm64",language:"en",steerDirectory:directory,requesters:async()=>[],headroom:async()=>({freeMegabytes:60000,pressure:"normal" as const,reachMegabytes:24000}),mayServe:async()=>false,quietMilliseconds:async()=>10**9,signal:new AbortController().signal,say:()=>{},state:store,now:()=>1_000_000+round*2_400_000,sleep:async()=>{round++;},rounds:4,infer:async(_reason,_signal,_published,megabytes)=>{asked.push(megabytes);return{ok:true,status:0,seconds:5,generation:1,detail:"refresh",peakMegabytes:1700};}});
 expect(asked.length).toBeGreaterThan(0);expect(asked[0]).toBeUndefined();
 expect(store.load()).toMatchObject({peakMegabytes:1700,peakKilledAtMs:null});
});

test("the typed refusal file of the gate is read as a number and nothing else is",()=>{
 const directory=mkdtempSync(join(tmpdir(),"wanted-refusal-"));scratch.push(directory);const file=join(directory,"read-refusal.json");
 expect(readGraphReadRefusalV1(file)).toBeUndefined();
 writeFileSync(file,JSON.stringify({kind:"unreachable",requestedMegabytes:19200,grantableMegabytes:11872}));expect(readGraphReadRefusalV1(file)).toBe(11872);
 writeFileSync(file,JSON.stringify({kind:"other",grantableMegabytes:5}));expect(readGraphReadRefusalV1(file)).toBeUndefined();
 writeFileSync(file,JSON.stringify({kind:"unreachable",grantableMegabytes:"11872"}));expect(readGraphReadRefusalV1(file)).toBeUndefined();
 writeFileSync(file,"capacity refused: 11872 MB");expect(readGraphReadRefusalV1(file)).toBeUndefined();
});
