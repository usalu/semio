/** 🧪️ A background refresh gives way to a ready landing and to a waiting interactive plan, never repeats a stuck failure with unchanged inputs and ends by stall long before its hard limit; the cases are `./🔣️.json`, their oracle `./🐍️.py`.
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdirSync,mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{announceLandingReadyV1,interactiveWaitingMillisecondsV1,landingReadyV1,refreshInputsV1,refreshYieldV1,withdrawLandingReadyV1}from"../🟦️.ts";
import{nextRefreshBackoffV1,refreshHeldBackV1,refreshStuckV1,type ReadFailureCauseV1,type RefreshBackoffV1}from"../../⏱️backoff/🟦️.ts";
import schema from"../../🧬️schema/🔣️.json"with{type:"json"};
import cases from"./🔣️.json"with{type:"json"};

const scratch=(body:(directory:string)=>void)=>{const directory=mkdtempSync(join(tmpdir(),"refresh-yield-"));try{body(directory);}finally{rmSync(directory,{recursive:true,force:true});}};

test("the standard-library oracle agrees with every case",()=>{
 const run=spawnSync("python3",[join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(run.stdout.trim()).toBe("ok");expect(run.status).toBe(0);
});

test("the yield decision",()=>{
 for(const row of cases.yield){
  const waiters=row.waiters.map(({waitedMilliseconds,...request})=>({arrivedAtMs:cases.nowMs-waitedMilliseconds,request}));
  expect(refreshYieldV1({landing:row.landing,interactiveWaitingMilliseconds:interactiveWaitingMillisecondsV1(waiters,cases.nowMs),ranMilliseconds:row.ranMilliseconds})??null,row.name).toBe(row.expected as never);
 }
});

test("landing announcements wait until they expire or are withdrawn",()=>{
 for(const row of cases.markers)scratch(directory=>{
  mkdirSync(directory,{recursive:true});
  for(const[name,value]of Object.entries(row.files))writeFileSync(join(directory,name),JSON.stringify(value));
  expect(landingReadyV1(directory,cases.nowMs),row.name).toBe(row.expected);
 });
 scratch(directory=>{
  announceLandingReadyV1(join(directory,"landing-ready"),7,cases.nowMs+1);expect(landingReadyV1(join(directory,"landing-ready"),cases.nowMs)).toBe(true);
  withdrawLandingReadyV1(join(directory,"landing-ready"),7);expect(landingReadyV1(join(directory,"landing-ready"),cases.nowMs)).toBe(false);
 });
});

test("a failure that gets nowhere with the same inputs holds the next refresh until the inputs change",()=>{
 for(const row of cases.backoff){
  const previous=(row.previous===null?undefined:{...row.previous,untilMs:0}) as RefreshBackoffV1|undefined,input={cause:row.cause as ReadFailureCauseV1,atMs:cases.nowMs,inputs:row.inputs,reached:row.reached};
  expect(refreshStuckV1(previous,input),row.name).toBe(row.stuck);
  const next=nextRefreshBackoffV1(previous,input);
  expect(next.untilMs-cases.nowMs,row.name).toBe(row.delayMilliseconds);
  expect(refreshHeldBackV1(next,{atMs:cases.nowMs,inputs:row.inputs}),row.name).toBe(true);
  expect(refreshHeldBackV1(next,{atMs:cases.nowMs,inputs:row.inputs+"x"}),row.name).toBe(false);
 }
});

test("the inputs digest follows the code, the limits and the declared files",()=>scratch(root=>{
 const first=refreshInputsV1(root,"code");expect(refreshInputsV1(root,"code")).toBe(first);expect(refreshInputsV1(root,"other")).not.toBe(first);
 writeFileSync(join(root,schema.definitions.Server.const.refreshInputFiles[0]!),"lock");expect(refreshInputsV1(root,"code")).not.toBe(first);
}));

test("the hard limit of a refresh is far above the stall limit and a full read of about 3 h",()=>{
 const server=schema.definitions.Server.const;
 expect(server.refreshMaximumMilliseconds).toBeGreaterThanOrEqual(12*3600000);expect(server.inferStallMilliseconds).toBeLessThan(server.refreshMaximumMilliseconds/10);
});
