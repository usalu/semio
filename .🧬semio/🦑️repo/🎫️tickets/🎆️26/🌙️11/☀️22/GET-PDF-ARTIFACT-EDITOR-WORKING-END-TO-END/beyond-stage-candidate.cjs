"use strict";
const fs=require("node:fs"),path=require("node:path"),assert=require("node:assert/strict"),ts=require("typescript"),Ajv=require("ajv"),vm=require("node:vm"),{DatabaseSync}=require("node:sqlite");
const root="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/";
const files=[root+"🚛️beyond-host/🟦️.ts",root+"🟦️.ts",root+"🧬️schema/🔣️.json"],original=Object.fromEntries(files.map(f=>[f,fs.readFileSync(f,"utf8")])),output={...original};
function edit(file,before,after){assert.equal(output[file].split(before).length,2,"source drift "+file+" "+before);output[file]=output[file].replace(before,after)}
let [beyond,offload,json]=files;
edit(beyond,'import {OFFLOAD_POLICY_V1,offloadTextsV1,type OffloadReasonV1} from "../📐️policy/🟦️.ts";','import {OFFLOAD_POLICY_V1,offloadTextsV1,type OffloadReasonV1} from "../📐️policy/🟦️.ts";\nimport type {OffloadStageV1} from "../🔌️client/🟦️.ts";');
edit(beyond,'attempt:(remainingMilliseconds:number)=>Promise<T>','attempt:(remainingMilliseconds:number,onStage:(stage:OffloadStageV1)=>void)=>Promise<T>');
edit(beyond,' const started=now();let known=false,localWait=0;',' const started=now();let known=false,localWait=0,claimed=false,everClaimed=false,closed=false,version=0,queueRequest=0;let stage:OffloadStageV1|undefined;');
edit(beyond,' const fallBack=(reason:string)=>{ports.report(offloadTextsV1(`beyondHost.fallback${suffix}`,{crate:ports.crate,reason,seconds:Math.ceil((now()-started)/1000)}));',' const fallBack=(reason:string)=>{ports.report(offloadTextsV1(everClaimed?"beyondHost.fallbackAfterClaim":`beyondHost.fallback${suffix}`,{crate:ports.crate,reason,seconds:Math.ceil((now()-started)/1000)}));');
const oldSay=` const say=async():Promise<void>=>{
  const queue=await ports.queue().catch(()=>undefined);
  ports.report(offloadTextsV1(\`beyondHost.waiting\${suffix}\`,{crate:ports.crate,queued:queue?.queued??"?",holders:queue?.holders===undefined||queue.holders.length===0?"?":queue.holders.join(", "),typical:queue?.typicalSeconds??"?",remaining:Math.ceil(remaining()/1000)}));
 };`;
const newSay=` const say=async():Promise<void>=>{
  if(closed)return;
  const key=stage==="EXECUTING"?"executing":stage==="COMPLETED"?"finishing":claimed?(stage==="QUEUED"||stage==="CACHE_CHECK"?"requeued":"pending"):remaining()<=0?"settling":undefined;
  if(key!==undefined){ports.report(offloadTextsV1(\`beyondHost.\${key}\`,{crate:ports.crate}));return;}
  const observed=version,request=++queueRequest;
  const queue=await ports.queue().catch(()=>undefined);
  if(closed||observed!==version||request!==queueRequest||remaining()<=0)return;
  ports.report(offloadTextsV1(\`beyondHost.waiting\${suffix}\`,{crate:ports.crate,queued:queue?.queued??"?",holders:queue?.holders===undefined||queue.holders.length===0?"?":queue.holders.join(", "),typical:queue?.typicalSeconds??"?",remaining:Math.ceil(remaining()/1000)}));
 };`;
edit(beyond,oldSay,newSay);
edit(beyond,' for(;;){\n  if(aborted())',' try{for(;;){\n  if(aborted())');
edit(beyond,'  const timer=setInterval(()=>{void say();},progress);\n  let outcome:T;\n  try{outcome=await ports.attempt(remaining());}finally{clearInterval(timer);}\n  if(outcome.kind==="done")return outcome;','  stage=undefined;claimed=false;version++;\n  const timer=setInterval(()=>{void say();},progress);\n  let outcome:T;\n  try{outcome=await ports.attempt(remaining(),next=>{stage=next;if(next==="EXECUTING"){claimed=true;everClaimed=true;}version++;});}finally{clearInterval(timer);version++;}\n  if(outcome.kind==="done"){try{ports.report(offloadTextsV1("beyondHost.done",{crate:ports.crate}));}catch{}return outcome;}');
edit(beyond,'  await sleep(retry,ports.signal);\n }\n}', '  await sleep(retry,ports.signal);\n }}finally{closed=true;version++;}\n}');
edit(offload,'attempt:async remaining=>{','attempt:async (remaining,onStage)=>{');
edit(offload,'onStage:stage=>{if(stage==="EXECUTING")clearTimeout(timer);input.onStage?.(stage);}','onStage:stage=>{if(stage==="EXECUTING")clearTimeout(timer);onStage(stage);input.onStage?.(stage);}');
const extra={en:{executing:"Unit {crate}: a worker has claimed the remote action; awaiting its result.",finishing:"Unit {crate}: the scheduler reports the remote action complete; checking its result.",requeued:"Unit {crate}: after a claim, the scheduler reports a queue or cache check; awaiting the remote operation.",pending:"Unit {crate}: the remote operation remains pending; its current scheduler stage is unknown.",settling:"Unit {crate}: the claim window elapsed; awaiting the current remote attempt's outcome.",done:"Unit {crate}: the remote attempt returned a result.",fallbackAfterClaim:"Unit {crate}: the remote attempt did not produce a usable result after {seconds} s ({reason}); proceeding to local admission."},de:{executing:"Einheit {crate}: Ein Worker hat die entfernte Aktion übernommen; das Ergebnis steht noch aus.",finishing:"Einheit {crate}: Der Scheduler meldet die entfernte Aktion als abgeschlossen; das Ergebnis wird geprüft.",requeued:"Einheit {crate}: Nach einer Übernahme meldet der Scheduler eine Warteschlange oder Cache-Prüfung; die entfernte Operation steht noch aus.",pending:"Einheit {crate}: Die entfernte Operation steht noch aus; ihr aktueller Scheduler-Status ist unbekannt.",settling:"Einheit {crate}: Das Übernahmefenster ist abgelaufen; das Ergebnis des aktuellen entfernten Versuchs steht noch aus.",done:"Einheit {crate}: Der entfernte Versuch hat ein Ergebnis geliefert.",fallbackAfterClaim:"Einheit {crate}: Der entfernte Versuch lieferte nach {seconds} s kein nutzbares Ergebnis ({reason}); die lokale Zulassung beginnt."}};
let parsed=JSON.parse(output[json]);
for(const lang of ["en","de"]){for(const [key,value] of Object.entries(extra[lang])){const anchor='      "beyondHost.alone":';let at=output[json].indexOf(anchor,lang==="en"?output[json].indexOf('"en": {',output[json].indexOf('"messages"')):output[json].indexOf('"de": {',output[json].indexOf('"messages"')));assert.ok(at>=0);output[json]=output[json].slice(0,at)+'      "beyondHost.'+key+'": '+JSON.stringify(value)+',\n'+output[json].slice(at)}}
parsed=JSON.parse(output[json]);
for(const lang of ["en","de"])for(const key of Object.keys(extra[lang]))assert.equal(parsed.messages[lang]["beyondHost."+key],extra[lang][key]);
for(const file of [beyond,offload]){const source=ts.createSourceFile(file,output[file],ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);assert.equal(source.parseDiagnostics.length,0,file+" syntax")}
const cases=JSON.parse(fs.readFileSync(path.join(__dirname,"beyond-stage-cases.json"),"utf8")),caseSchema=JSON.parse(fs.readFileSync(path.join(__dirname,"beyond-stage-cases.schema.json"),"utf8")),validate=new Ajv({strict:false}).compile(caseSchema);assert.ok(validate(cases));
const db=new DatabaseSync(":memory:");db.exec("create table cases(phase text, claimed integer, remaining integer, expected text)");
for(const row of cases.rows)db.prepare("insert into cases values(?,?,?,?)").run(row.phase,+row.claimed,row.remaining,row.expected);
const sql="select expected, case when phase='EXECUTING' then 'executing' when phase='COMPLETED' then 'finishing' when claimed=1 and phase in ('QUEUED','CACHE_CHECK') then 'requeued' when claimed=1 then 'pending' when remaining<=0 then 'settling' else 'waiting' end actual from cases";
for(const row of db.prepare(sql).all())assert.equal(row.actual,row.expected);
async function run(){
 const js=ts.transpileModule(output[beyond].replace(/^import .*;$/gmu,""),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText;
 let tick,now=0,stage,finish,queueFinish,lines=[],queueCalls=0;
 const text=(key,args)=>["en","de"].map(lang=>Object.entries(args).reduce((text,[key,value])=>text.replaceAll("{"+key+"}",String(value)),parsed.messages[lang][key])).join("\n");
 const context={exports:{},OFFLOAD_POLICY_V1:parsed.policy,offloadTextsV1:text,sleepUnlessAborted:async()=>{},setInterval:fn=>{tick=fn;return 1},clearInterval:()=>{},Promise,Math,Date};
 vm.runInNewContext(js,context);const awaiter=context.exports.awaitBeyondHostV1({crate:"unit",claimMilliseconds:1000,now:()=>now,attempt:async(_remaining,onStage)=>{stage=onStage;return await new Promise(resolve=>{finish=resolve})},queue:async()=>{queueCalls++;return await new Promise(resolve=>{queueFinish=resolve})},report:line=>lines.push(line)});
 tick();assert.equal(queueCalls,1);stage("EXECUTING");now=2000;tick();assert.match(lines.at(-1),/claimed/);queueFinish({queued:5});await Promise.resolve();await Promise.resolve();assert.equal(lines.length,1,"stale queue is suppressed");
 stage("QUEUED");tick();assert.match(lines.at(-1),/queue or cache check/);
 stage("COMPLETED");tick();assert.match(lines.at(-1),/checking its result/);
 finish({kind:"done"});const answer=await awaiter;assert.equal(answer.kind,"done");assert.match(lines.at(-1),/returned a result/);const count=lines.length;tick();await Promise.resolve();assert.equal(lines.length,count,"no reports after terminal");
 let finish2,queues=[],rows=[];now=0;
 const second=context.exports.awaitBeyondHostV1({crate:"unit",claimMilliseconds:1000,now:()=>now,attempt:async()=>await new Promise(resolve=>{finish2=resolve}),queue:async()=>await new Promise(resolve=>{queues.push(resolve)}),report:line=>rows.push(line)});
 tick();tick();assert.equal(queues.length,2);queues[0]({queued:1});await Promise.resolve();await Promise.resolve();assert.equal(rows.length,0,"older overlapping queue observation is suppressed");
 queues[1]({queued:2});await new Promise(resolve=>setImmediate(resolve));assert.match(rows[0],/2 waiting/);
 now=1100;tick();assert.match(rows.at(-1),/claim window elapsed/);assert.doesNotMatch(rows.at(-1),/compiles here/);
 finish2({kind:"local",reason:"cancelled",detail:""});const stopped=await second;assert.equal(stopped.reason,"cancelled");
 const sequence=async textSource=>{let clock=0,attempts=[],count=0;const js=ts.transpileModule(textSource.replace(/^import .*;$/gmu,""),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText;const ctx={exports:{},OFFLOAD_POLICY_V1:parsed.policy,offloadTextsV1:text,sleepUnlessAborted:async ms=>{clock+=ms},setInterval:()=>1,clearInterval:()=>{},Promise,Math,Date};vm.runInNewContext(js,ctx);const result=await ctx.exports.awaitBeyondHostV1({crate:"unit",claimMilliseconds:1000,retryMilliseconds:200,now:()=>clock,attempt:async remaining=>{attempts.push(remaining);return ++count===1?{kind:"local",reason:"infrastructure",detail:""}:{kind:"done"}},queue:async()=>undefined,report:()=>{}});return {result:JSON.parse(JSON.stringify(result)),attempts,clock}};
 assert.deepEqual(await sequence(original[beyond]),await sequence(output[beyond]),"retry outcomes and claim windows");
 console.log("actual in-memory beyond-host function passed overlapping queue, settling, cancellation, stale queue, claimed-after-zero, requeue, finishing, terminal and unchanged retry controls");
}
run().then(()=>{
 console.log("schema-first bilingual messages, exact anchors, TS syntax and independent SQLite phase cases passed");
 if(process.argv.includes("--emit-patch")){const {createTwoFilesPatch}=require("diff");const patch=files.map(f=>createTwoFilesPatch("a/"+f,"b/"+f,original[f],output[f],"","",{context:3})).join("");const dest=path.join(__dirname,"🗑️generated","beyond-host-progress.patch");fs.writeFileSync(dest,patch,{flag:"wx"});console.log("wrote "+dest)}
}).catch(error=>{console.error(error);process.exitCode=1});
