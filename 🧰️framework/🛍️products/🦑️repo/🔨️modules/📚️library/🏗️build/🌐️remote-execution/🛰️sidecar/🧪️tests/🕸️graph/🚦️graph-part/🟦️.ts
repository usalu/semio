/** 🚦️ Contract: the time after which a background read gives way to interactive work counts from the beginning of its graph part, because its preparation is lost with every stop; a preparation that outlives its allowance counts again, and the wait for memory never does. A read that is asked to end gives way and does not fail, unless the memory warden asked. The clock is a table of cases; a real detached read shows what the server asks with.
 * @see ../../../🕸️graph/🔭️read/🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{chmodSync,existsSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{refreshRanMillisecondsV1,refreshYieldPolicyV1}from"../../../../../🪪️graph-state/🙋️wanted/🚦️yield/🟦️.ts";
import{wantedServerPolicyV1}from"../../../../../🪪️graph-state/🙋️wanted/🛠️server/🟦️.ts";
import{GRAPH_READ_FILES_V1,inferGraphReadV1,settleGraphReadV1}from"../../../🕸️graph/🔭️read/🟦️.ts";
import table from"./🔣️.json"with{type:"json"};

const made:string[]=[];
afterAll(()=>{for(const path of made)rmSync(path,{recursive:true,force:true});});

test("the clock of the give-way rule",()=>{
 expect(refreshYieldPolicyV1.interactiveRunMinimumMilliseconds).toBe(table.minimumMilliseconds);
 expect(refreshYieldPolicyV1.preparationMaximumMilliseconds).toBe(table.preparationMilliseconds);
 for(const row of table.cases)expect(refreshRanMillisecondsV1({preparingMs:row.preparingMs??undefined,graphBeganMs:row.beganMs??undefined,nowMs:row.nowMs}),row.name).toBe(row.ran);
});

test.skipIf(process.platform==="win32")("a real read asks with the time of its graph part, not with its age",async()=>{
 const folder=mkdtempSync(join(tmpdir(),"graph-part-")),directory=mkdtempSync(join(tmpdir(),"graph-part-dir-"));made.push(folder,directory);
 const command=join(folder,"repo"),ledger=(done:number)=>`echo "[owners] owners ${done} of 9 done: 0 present, ${done} fetched from the fleet, 0 inferred here (0 running), 0 wanted from the fleet, 0 stale in the fleet" >&2`;
 writeFileSync(command,["#!/bin/sh","sleep 1.5",ledger(0),"sleep 0.6",ledger(1),"sleep 0.6","exit 0",""].join("\n"));chmodSync(command,0o755);
 const asked:number[]=[],started=Date.now(),policy={...wantedServerPolicyV1,watchMilliseconds:40,readBeatMilliseconds:50,readPollMilliseconds:40,refreshYield:{...wantedServerPolicyV1.refreshYield,pollMilliseconds:50}};
 const answer=await inferGraphReadV1({command,cwd:tmpdir(),environment:{},reason:"refresh",signal:undefined,language:"en",directory,policy,yields:async(ran:number)=>{asked.push(ran);return undefined;}});
 const elapsed=Date.now()-started;expect(answer.ok).toBe(true);expect(elapsed).toBeGreaterThan(2500);
 expect(asked[0],"nothing counts while it prepares").toBe(0);
 expect(Math.max(...asked),"the graph part counts").toBeGreaterThan(300);
 expect(Math.max(...asked),"the preparation of 1.5 s does not").toBeLessThan(elapsed-1400);
},30000);

test.skipIf(process.platform==="win32")("a read that is asked to end gave way, it did not fail; asked by the memory warden it is a memory kill",async()=>{
 const folder=mkdtempSync(join(tmpdir(),"graph-asked-")),directory=mkdtempSync(join(tmpdir(),"graph-asked-dir-"));made.push(folder,directory);
 const command=join(folder,"repo"),record=join(directory,GRAPH_READ_FILES_V1.record);
 writeFileSync(command,["#!/bin/sh","trap 'exit 130' INT","echo begun >&2","while :; do sleep 0.1; done",""].join("\n"));chmodSync(command,0o755);
 const policy={...wantedServerPolicyV1,watchMilliseconds:40,readBeatMilliseconds:50,readPollMilliseconds:40},reading=inferGraphReadV1({command,cwd:tmpdir(),environment:{},reason:"refresh",signal:undefined,language:"en",directory,policy,cancels:async()=>[]});
 const rowOf=()=>{try{return JSON.parse(readFileSync(record,"utf8")) as{runner:number;read:number|null};}catch{return undefined;}},until=Date.now()+15000;
 while(!(existsSync(record)&&rowOf()?.read!=null&&readFileSync(join(directory,GRAPH_READ_FILES_V1.log),"utf8").includes("begun"))){if(Date.now()>until)throw Error("the read did not begin");await Bun.sleep(20);}
 const first=rowOf()!;process.kill(first.runner,"SIGINT");
 const answer=await reading;
 expect(answer).toMatchObject({ok:false,status:130,yielded:"asked"});expect(answer.cause).toBeUndefined();
 const warden=await settleGraphReadV1({cancels:async()=>[{megabytes:700}] as never},directory,first as never,{...answer,yielded:"asked"});
 expect(warden.yielded).toBeUndefined();expect(warden.cause).toBe("memory-kill");
},30000);
