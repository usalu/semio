/** 🚦️ Contract: `repo fleet run` shows where an offloaded run is while it runs, with the time since its start, in the language of the run, from the phases of the client, the state lines and the recognised lines of the worker in the one output stream and the progress; Ctrl-C (the abort signal) in every state ends in "cancelled while <state>", stops the run and removes its registry entry. A fake worker drives every state in order.
 * @see ../../🚦️states/🟦️.ts */
import {expect,test} from "bun:test";
import {mkdtempSync,readdirSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {runFleetRunCliV1} from "../🟦️.ts";
import {CHECKOUT_TEST_POLICY_V1,encodeCheckoutTestChunkV1} from "../../../🔬️checkout-test/📐️policy/🟦️.ts";
import {encodeProtobufV1,REAPI_V1} from "../../../../📡️wire/📦️protobuf/🟦️.ts";
import {remoteStateNoteLineV1} from "../../🚦️states/🟦️.ts";

const pieces=[
 remoteStateNoteLineV1({state:"waiting-on-worker",step:"checkout"}),
 "[capacity] run-many: work has to run, waiting 12s to grow the reservation from 418 MB to 2048 MB: an earlier request has priority\n",
 "Capturing a consistent source snapshot for repo test-file ...\n",
 "[test-file] 1/3 a/🟦️.test.ts (suite x)\n",
];
type Stop="none"|"preparing-here"|"waiting-for-worker"|"accepted"|"waiting-on-worker"|"preparing-on-worker"|"running"|"returning";
const consumed:Record<string,number>={accepted:0,"waiting-on-worker":1,"preparing-on-worker":3,running:4};

async function drive(stop:Stop,language:"en"|"de"){
 const root=mkdtempSync(join(tmpdir(),"fleet-states-")),registry=join(root,"registry"),abort=new AbortController(),all:string[]=[],display=all,diagnostics=all;
 let nonce="",index=0,offset=0,calls=0;const done=Promise.withResolvers<void>();
 const cancelNow=():void=>{abort.abort();};
 try{
  const code=await runFleetRunCliV1(root,["run","--on=any","leases","status"],{SEMIO_LANGUAGE:language,SEMIO_FLEET_RUN_FALLBACK:"off"},line=>display.push(line),{scratch:root,registry,signal:abort.signal,progress:line=>diagnostics.push(line),states:line=>diagnostics.push(line),ports:{
   now:()=>0,
   replica:{origin:"requester",cut:async()=>({requester:{segment:1,bytes:1}}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>"cut"},
   candidates:async()=>[{origin:"g1-m17"}],
   openSession:async()=>({endpoint:"http://fixture.invalid",content:{} as never,instance:"main",token:undefined,executionToken:undefined,workspace:undefined}),
   ship:async({spec})=>{
    nonce=JSON.parse(readFileSync(spec.files.get(CHECKOUT_TEST_POLICY_V1.request.path)!,"utf8")).nonce;
    if(stop==="preparing-here")cancelNow();
    return {digest:{hash:"a",size_bytes:1},files:1,bytes:1,uploaded:1,repair:async()=>undefined,release:async()=>{}};
   },
   execute:async({onStage})=>{
    if(stop==="waiting-for-worker"){cancelNow();return {kind:"declined",reason:"cancelled",detail:""};}
    onStage?.("EXECUTING");
    if(!abort.signal.aborted)await Promise.race([done.promise,new Promise<void>(resolve=>abort.signal.addEventListener("abort",()=>resolve(),{once:true}))]);
    if(abort.signal.aborted)return {kind:"declined",reason:"cancelled",detail:""};
    return {kind:"done",actionResult:{},cached:false,origin:"g1-m17"};
   },
   readChunk:async()=>{
    calls++;
    if(stop==="accepted"){if(calls>1)cancelNow();return;}
    if(stop in consumed&&index===consumed[stop]){cancelNow();return;}
    if(index===pieces.length){done.resolve();return;}
    const data=Buffer.from(pieces[index]!);
    const encoded=encodeCheckoutTestChunkV1({version:1,nonce,index,offset,origin:"g1-m17",data:data.toString("base64"),last:false});
    index++;offset+=data.length;
    return encodeProtobufV1(REAPI_V1.actionResult,{stderr_raw:encoded});
   },
   read:async()=>{
    if(stop==="returning")cancelNow();
    return {directory:new Map(),files:new Map(),exitCode:0,stderr:Buffer.alloc(0),stdout:Buffer.from(JSON.stringify({version:1,kind:"operation",origin:"g1-m17",operation:"leases status",status:"done",exitCode:0,seconds:1,tail:{stdout:"",stderr:""}}))};
   },
  }});
  return {code,display,diagnostics,left:readdirSync(registry).filter(file=>file.endsWith(".json"))};
 }finally{rmSync(root,{recursive:true,force:true});}
}

const lines=(run:{display:string[];diagnostics:string[]})=>run.display;

test("a run tells its states in order while it runs, with the elapsed time, in English and in German",async()=>{
 const en=await drive("none","en"),de=await drive("none","de");
 expect(en.code).toBe(0);expect(de.code).toBe(0);
 const text=(run:{display:string[];diagnostics:string[]})=>lines(run).join("\n");
 const order=["preparing here:","waiting on g1-m17: its checkout is catching up","memory: its reservation grows from 418 to 2048 MB (12 s)","g1-m17 is preparing: capturing a consistent source snapshot","on g1-m17: 1 of 3","returning the result:"];
 let at=-1;for(const part of order){const next=text(en).indexOf(part,at+1);expect(next,part).toBeGreaterThan(at);at=next;}
 const german=["bereite hier vor:","warte auf g1-m17: sein Checkout holt den Schnitt dieser Maschine nach","Speicher: seine Reservierung wächst von 418 auf 2048 MB (12 s)","g1-m17 bereitet vor: nimmt einen konsistenten Quell-Schnappschuss auf","auf g1-m17: 1 von 3","gebe das Ergebnis zurück:"];
 at=-1;for(const part of german){const next=text(de).indexOf(part,at+1);expect(next,part).toBeGreaterThan(at);at=next;}
 expect(lines(en).filter(line=>/^\[\d+ s\] leases status: /u.test(line)).length).toBeGreaterThanOrEqual(6);
 expect(text(en)).not.toContain("[state]");
 expect(en.left).toEqual([]);
},60000);

for(const stop of ["preparing-here","waiting-for-worker","accepted","waiting-on-worker","preparing-on-worker","running","returning"] as const){
 const words={"preparing-here":["cancelled while preparing here","abgebrochen während der Vorbereitung hier"],"waiting-for-worker":["cancelled while waiting for a worker","abgebrochen während des Wartens auf einen Worker"],accepted:["cancelled while accepted by a worker","abgebrochen während der Annahme durch einen Worker"],"waiting-on-worker":["cancelled while waiting on the worker","abgebrochen während des Wartens auf den Worker"],"preparing-on-worker":["cancelled while the worker was preparing","abgebrochen während der Vorbereitung auf dem Worker"],running:["cancelled while running","abgebrochen während des Laufs"],returning:["cancelled while returning the result","abgebrochen während der Rückgabe des Ergebnisses"]}[stop];
 test(`a cancel while ${stop} says so once, stops the run and leaves no registry entry`,async()=>{
  for(const [at,language] of (["en","de"] as const).entries()){
   const run=await drive(stop,language),all=lines(run).filter(line=>line.includes(words[at]!));
   expect(all.length,`${language} ${stop}`).toBe(1);
   expect(run.code,`${language} ${stop}`).toBe(2);
   expect(run.left,`${language} ${stop}`).toEqual([]);
  }
 },60000);
}
