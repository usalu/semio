/** 💓️ Contract: a question to the admission broker that can be asked again (`probe`, `recall`) survives a connection that drops after it was made (the broker restarted under a landing): it is asked again once and answered; a report that has an effect (`cached`) is asked once; a broker that is not there is no broker at once, without a second try.
 * @see ../../🛰️broker/🟦️.ts
 * @see ../../../../../🏗️build/💓️renewal/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {createServer,type Server} from "node:net";
import {Database} from "bun:sqlite";
import {tmpdir} from "node:os";
import {join} from "node:path";
import type {AdmitFactsV1} from "../../🔏️key/🟦️.ts";
import vectors from "./replay.json" with {type:"json"};
import {awaitBrokerHeadroomV1,awaitsAdmissionV1,brokerHeadroomV1,brokerWouldWaitV1,recallProvenanceV1,replayCachedUnitV1} from "../../🛰️broker/🟦️.ts";

const roots:string[]=[],servers:Server[]=[];
afterAll(()=>{for(const server of servers)server.close();for(const root of roots)rmSync(root,{recursive:true,force:true});});
const facts={crate:"syn",package:"syn",version:"2.0.0",target:"host",crateTypes:["lib"],outDir:"/o",extraFilename:"-1",source:"/s/lib.rs",manifestDir:"/s",primary:false,emitsLink:false,buildScriptOutDir:null,externs:[]} as unknown as AdmitFactsV1;

async function broker(dropFirst:number,admitted=true){
 const root=mkdtempSync(join(tmpdir(),"semio-renew-")),endpoint=join(root,"b.sock"),seen:string[]=[];roots.push(root);
 const server=createServer(socket=>{let text="";socket.on("error",()=>undefined);socket.on("data",chunk=>{text+=chunk;if(!text.includes("\n"))return;const row=JSON.parse(text.split("\n")[0]!);text="";seen.push(row.op);if(seen.length<=dropFirst){socket.destroy();return;}socket.end(JSON.stringify(row.op==="probe"?{v:1,op:"headroom",wait:true}:{v:1,op:"verdict",admitted})+"\n");});});
 servers.push(server);await new Promise<void>(done=>server.listen(endpoint,done));
 return{environment:{SEMIO_BUILD_BROKER:endpoint,SEMIO_BUILD_PASS:"p1",SEMIO_UNIT_CACHE_BROKER_REPLAY:"on"},seen,endpoint};
}

test("a probe whose connection drops after it was made is asked again and answered",async()=>{
 const{environment,seen}=await broker(1);
 expect(await brokerWouldWaitV1(environment,facts)).toBe(true);
 expect(seen).toEqual(["probe","probe"]);
});

test("a probe that is dropped on every try ends as no answer after the declared tries, never as a hang",async()=>{
 const{environment,seen}=await broker(99),started=Date.now();
 expect(await brokerWouldWaitV1(environment,facts)).toBeUndefined();
 expect(seen).toEqual(["probe","probe"]);
 expect(Date.now()-started).toBeLessThan(2000);
});

test("a report that has an effect is asked once even when its connection drops",async()=>{
 const{environment,seen}=await broker(1);
 expect(await replayCachedUnitV1(environment,facts,"key",null)).toBe("no-reply");
 expect(seen).toEqual(["cached"]);
});

test("a broker that is not there is no broker at once, without a second try",async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-renew-"));roots.push(root);
 const started=Date.now();
 expect(await brokerWouldWaitV1({SEMIO_BUILD_BROKER:join(root,"gone.sock"),SEMIO_BUILD_PASS:"p1",SEMIO_UNIT_CACHE_BROKER_REPLAY:"on"},facts)).toBeUndefined();
 expect(Date.now()-started).toBeLessThan(500);
});

test("replay capability and broker verdict decide one closed outcome",async()=>{
 using db=new Database(":memory:");
 const oracle=db.query("select case when ?1='unsupported' then 'unsupported' when ?1='on' then case ?2 when 'drop' then 'no-reply' else ?2 end else 'disabled' end outcome, case when ?1='on' then 1 else 0 end requests");
 for(const row of vectors){
  const {environment,seen}=await broker(row.reply==="drop"?1:0,row.reply==="recorded");
  const actual=await replayCachedUnitV1({...environment,SEMIO_UNIT_CACHE_BROKER_REPLAY:row.mode??undefined},facts,"key",null);
  expect({outcome:actual,requests:seen},row.name).toEqual({outcome:row.outcome,requests:row.requests});
  expect(oracle.get(row.mode,row.reply),row.name).toEqual({outcome:actual,requests:seen.length});
 }
});

test("a broker without replay support is asked nothing: headroom, measurements and the queue answer at once",async()=>{
 const{environment,seen}=await broker(0),native={...environment,SEMIO_UNIT_CACHE_BROKER_REPLAY:"unsupported"},started=Date.now();
 expect(await awaitBrokerHeadroomV1(native,facts)).toBe("none");
 expect(await brokerHeadroomV1(native,facts,"a".repeat(64))).toBeUndefined();
 expect(await recallProvenanceV1(native,facts,"a".repeat(64))).toBeUndefined();
 expect(await awaitsAdmissionV1(native,[process.pid])).toBeUndefined();
 expect(seen).toEqual([]);
 expect(Date.now()-started).toBeLessThan(500);
});
