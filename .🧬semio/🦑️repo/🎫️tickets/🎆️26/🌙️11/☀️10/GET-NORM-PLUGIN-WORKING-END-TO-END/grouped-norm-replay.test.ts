import {test,expect} from "bun:test";
import {EventEmitter} from "node:events";
import {PassThrough} from "node:stream";
import type {ChildProcess} from "node:child_process";
import cases from "./grouped-norm-replay-cases.json";
import {join} from "node:path";
import {loadGroupedNormReplayV1} from "./grouped-norm-loader.ts";
const loaded=await loadGroupedNormReplayV1(process.env.NORM_GROUPED_TEST_HELD?undefined:join(import.meta.dirname,"🗑️generated/no-held-gate"));
const {groupedNormReplayV1,probeGroupedReplayV1}=loaded.core;
test("selected replay matches requested test source",()=>expect(loaded.held).toBe(Boolean(process.env.NORM_GROUPED_TEST_HELD)));

test("readiness requests a successful HTML document",async()=>{
 let status=200,contentType="text/html; charset=utf-8",accept="";
 const server=Bun.serve({hostname:"127.0.0.1",port:0,fetch(request){accept=request.headers.get("accept")??"";if(accept==="text/x-vite-ping")return new Response(null,{status:204});return new Response(status===204?null:"document",{status,headers:{"content-type":contentType}});}});
 try{const url=`http://127.0.0.1:${server.port}/`,signal=new AbortController().signal;expect(await probeGroupedReplayV1(url,signal)).toBe(true);expect(accept).toBe("text/html");status=204;expect(await probeGroupedReplayV1(url,signal)).toBe(false);status=200;contentType="application/json";expect(await probeGroupedReplayV1(url,signal)).toBe(false);}finally{server.stop(true);}
});

for(const row of cases)test(`grouped replay ${row.name}`,async()=>{
 const children:ChildProcess[]=[],calls:{args:readonly string[];env:NodeJS.ProcessEnv}[]=[],controller=new AbortController();let probes=0,stopped=0,ended=0;
 if(row.cancelBeforeStart)controller.abort(Error("Cancelled"));
 const child=()=>{const c=Object.assign(new EventEmitter(),{stdin:new PassThrough(),stdout:new PassThrough(),stderr:new PassThrough(),exitCode:null,signalCode:null,pid:123});children.push(c as unknown as ChildProcess);return c;};
 const run=groupedNormReplayV1({root:"/work",source:"/cut",cohort:"eurocode",routes:["en1990","en1991"],port:1234,server:"/server.ts",suite:"/suite.ts",browserPath:"/browsers",environment:{SEMIO_HOST_CAPACITY_GRANT:"held"},signal:controller.signal,readyMs:500,cleanupMs:20},{
  start:(args,env)=>{
   calls.push({args,env});const c=child();
   if(calls.length===1){c.stdin.on("end",()=>{ended++;c.emit("close",0,null);});c.stdin.resume();setImmediate(()=>{if(row.serverExit)c.emit("close",1,null);else if(row.marker!==false&&!row.cancel)c.stdout.write(`Standards replay listening on http://127.0.0.1:${env.SEMIO_TECH_PLAY_PORT??6034}/\n`);});}
   else if(row.exitDuringTest)setImmediate(()=>children[0]!.emit("close",1,null));
   else setImmediate(()=>c.emit("close",row.testCode,null));
   return c as unknown as ChildProcess;
  },
  stop:async c=>{stopped++;c.emit("close",null,"SIGTERM");},
  probe:async()=>{probes++;return row.probe!==false;},write:()=>{},
 });
 if(row.cancel)setTimeout(()=>controller.abort(Error("Cancelled")),5);
 if(row.error)await expect(run).rejects.toThrow(row.error);else expect(await run).toBe(row.expect);
 if(row.cancelBeforeStart){expect(calls).toHaveLength(0);return;}
 expect(calls[0]!.env).toMatchObject({NORM_PLAY_REPLAY_SOURCE:"/cut",NORM_PLAY_REPLAY_COHORT:"eurocode",NORM_PLAY_REPLAY_PROFILE:"release",NORM_PLAY_SUPERVISED:"1",SEMIO_TECH_PLAY_PORT:"1234",SEMIO_HOST_CAPACITY_GRANT:"held"});
 if(!row.serverExit)expect(ended+stopped).toBeGreaterThan(0);
 if(row.expect!==undefined){expect(probes).toBe(1);expect(calls).toHaveLength(2);expect(calls[1]!.args).toEqual(["tools","exec","--light","bun","--","test","/suite.ts"]);expect(calls[1]!.env).toMatchObject({PLAYWRIGHT_BASE_URL:"http://127.0.0.1:1234/",NORM_ROUTE_IDS:"en1990,en1991",SEMIO_TEST_FILE_OFFLOAD:"never",PLAYWRIGHT_BROWSERS_PATH:"/browsers",SEMIO_HOST_CAPACITY_GRANT:"held"});}
 else expect(calls).toHaveLength(row.exitDuringTest?2:1);
});