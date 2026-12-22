/** 🔎️ Contract: when every worker asked by `repo fleet run --on any` turned the operation away for a momentary reason only (memory, headroom, slots, load), the operation waits in the scheduler queue for any compatible worker (unpinned, `semio-offload=queue`) within the declared budget and says what it waits for in English and German; a permanent reason, an unreadable refusal or a failure of the fleet ends the run at once; workers the scheduler's load table marks absent are no candidates. It equals an independent Python oracle.
 * @see ./waiting.py, ../🔌️client/🟦️.ts */
import{spawnSync}from"node:child_process";
import{mkdtempSync,rmSync}from"node:fs";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{expect,test}from"bun:test";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import{rankRemoteWorkersByLoadV1,remoteDeclineOfV1}from"../🔌️client/🟦️.ts";
import{runFleetRunCliV1}from"../⌨️command/🟦️.ts";
import fixture from"./waiting.json"with{type:"json"};

const oracle=():boolean[]=>{
 const done=spawnSync("python3",["-I",fileURLToPath(new URL("./waiting.py",import.meta.url)),fileURLToPath(new URL("./waiting.json",import.meta.url)),fileURLToPath(new URL("../🧬️schema/🔣️.json",import.meta.url))],{encoding:"utf8"});
 expect(done.status,done.stderr).toBe(0);
 return JSON.parse(done.stdout) as boolean[];
};

test("the fixture agrees with the independent oracle and the schema's closed refusal",()=>{
 const expected=oracle();
 for(const [at,row] of fixture.scenarios.entries())expect(row.queued,row.name).toBe(expected[at]!);
 expect(remoteDeclineOfV1("g1-m10 refused")).toBeUndefined();
 expect(remoteDeclineOfV1(fixture.scenarios[0]!.declines[0])).toMatchObject({worker:"g1-m10",stage:"refused",predicate:"memory",kind:"momentary",measured:100,needed:512});
 expect(remoteDeclineOfV1(fixture.scenarios[1]!.declines[0])).toMatchObject({worker:"g1-m03",stage:"excluded",predicate:"absent",kind:"permanent"});
 const said=fixture.scenarios.at(-1)!.declines[0]!;
 expect(remoteDeclineOfV1(said)).toMatchObject({worker:"g1-m11",stage:"refused",predicate:"not-ready",kind:"permanent",message:said.slice(said.indexOf('saying "')+8,-2)});
 expect(remoteDeclineOfV1(said)?.message).toEndWith("ist gescheitert (blocked: a.ts:1:1 broken)");
 expect(remoteDeclineOfV1(said.replace("refused by not-ready saying","excluded by headroom saying"))).toBeUndefined();
});

test("the run waits in the scheduler queue only when the oracle says so, and names what it waits for",async()=>{
 const expected=oracle();
 for(const [at,row] of fixture.scenarios.entries()){
  for(const language of["en","de"] as const){
   const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"waiting-")),progress:string[]=[],shipped:string[]=[];
   let asked=0;
   try{
    const workers=row.declines.map((text,index)=>/pinned to ([A-Za-z0-9._-]+)\)/u.exec(text)?.[1]??"g1-w"+index);
    const ports={registry:join(root,"registry"),scratch:root,progress:(line:string)=>progress.push(line),ports:{replica:{origin:"requester",cut:async()=>({}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>undefined},candidates:async()=>workers.map(origin=>({origin})),openSession:async()=>({endpoint:"http://example.test",content:{},instance:"test",executionToken:undefined,workspace:undefined}),ship:async(input:unknown)=>{shipped.push(JSON.stringify(input));return{digest:{hash:"a",size_bytes:1},repair:async()=>{},release:async()=>{}};},execute:async()=>{const pin=/"semio-pin","value":"([^"]+)"/u.exec(shipped.at(-1)!)?.[1],detail=pin===undefined?undefined:row.declines[workers.indexOf(pin)];asked++;return detail===undefined?{kind:"declined",reason:"queue-timeout",detail:"queue"}:{kind:"declined",reason:detail==="queue"?"queue-timeout":"no-idle-machine",detail};}}};
    expect(await runFleetRunCliV1(root,["run","leases","status","--on=any","--seconds="+fixture.budgetSeconds],{SEMIO_LANGUAGE:language,SEMIO_FLEET_RUN_WIRE:"1"},()=>{},ports as never),row.name).toBe(2);
    expect(asked===row.declines.length+1,row.name).toBe(expected[at]!);
    const lines=progress.filter(line=>line.includes(language==="en"?"waiting in the scheduler queue":"wartet in der Warteschlange"));
    if(expected[at]!){const last=shipped.at(-1)!;expect(last,row.name).toContain('"semio-offload","value":"queue"');expect(last,row.name).not.toContain("semio-pin");}
    expect(lines.length,row.name).toBe(expected[at]!?1:0);
    const wanted=row[language];
    if(wanted!==null)expect(progress.filter(line=>!line.startsWith("Fleet")&&line!==""),row.name).toEqual(wanted);
   }finally{rmSync(root,{recursive:true,force:true});}
  }
 }
});

test("a worker the scheduler's fresh load table marks absent is no candidate; a stale mark is not believed",async()=>{
 const rows=(state:string,age:number)=>({expireSeconds:30,machines:["a","b","c"].map(origin=>({origin,headroom:true,ageSeconds:origin==="b"?age:1,worker:{state:origin==="b"?state:"idle"},freeMegabytes:4000,availableMegabytes:9000}))});
 const candidates=["a","b","c"].map(origin=>({origin}));
 expect((await rankRemoteWorkersByLoadV1(candidates,async()=>rows("absent",1) as never)).map(row=>row.origin).sort()).toEqual(["a","c"]);
 expect((await rankRemoteWorkersByLoadV1(candidates,async()=>rows("absent",99) as never)).map(row=>row.origin).sort()).toEqual(["a","b","c"]);
 expect(schema.policy.waiting.excluded).not.toContain("absent");
});
