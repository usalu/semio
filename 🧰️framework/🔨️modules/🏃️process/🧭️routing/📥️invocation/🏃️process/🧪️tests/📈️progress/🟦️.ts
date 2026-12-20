import {LANGUAGE_PROTOCOL_V1,noticeLanguagesV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import { expect, spyOn } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { compileJsonSchemaSubset } from "../../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import type { ScriptProgress } from "../../../🟦️.ts";
import { createScriptProcessEnvelope, formatScriptProcessActivityV1, requireIssuedScriptInvocationV1, createIssuedResourceControlV1, withScriptInvocationSignalV1 } from "../../🟦️.ts";
import{withFixtureRootEnvelopeV1}from"../🌱️fixture-root/🟦️.ts";
import {readFileSync} from "node:fs";
import contract from "../../🧬️schema/📈️progress.json";
import fixture from "../🧫️fixtures/📈️progress/🔣️.json";
import sourceCadence from "./source-cadence.json";
import{defineTestAdapter}from"@semio-tech/framework/test/adapter";

const languageVariables = [LANGUAGE_PROTOCOL_V1.explicitVariable,LANGUAGE_PROTOCOL_V1.preferenceListVariable,...LANGUAGE_PROTOCOL_V1.environmentOrder];

async function scenario0(){
  const database = new Database(":memory:");
  expect(new Ajv({strict:true}).compile(contract)(contract.const)).toBe(true);
  expect(compileJsonSchemaSubset(contract).validate(contract.const)).toEqual([]);
  const names = languageVariables, saved = Object.fromEntries(names.map(name => [name, process.env[name]]));
  for (const name of names) delete process.env[name];
  process.env.LANG = "en";
  try {
    for (const row of fixture.cases) {
      const progress = row.progress as ScriptProgress, activity = progress.activity;
      const oracle = database.query("select case when ?1 is null or ?1<?2 then null else ?3||' remains active on '||?4||' ('||?5||', '||cast(round(?1/1000.0) as integer)||' s)' end message").get(activity?.elapsedMs ?? null, contract.const.minimumElapsedMilliseconds, progress.command, activity?.resource ?? null, activity?.mode ?? null) as {message:string|null};
      expect(oracle.message).toBe(row.expected);
      expect(formatScriptProcessActivityV1(progress, { LANG: "en" })).toBe(row.expected);
      const german = database.query("select case when ?1 is null or ?1<?2 then null else replace(replace(replace(replace(json_extract(?3,'$.template'),'{command}',?4),'{resource}',?5),'{mode}',json_extract(?3,'$.modes.'||?6)),'{seconds}',cast(round(?1/1000.0) as integer)) end message").get(activity?.elapsedMs ?? null, contract.const.minimumElapsedMilliseconds, JSON.stringify(contract.const.longActivity.labels.de), progress.command, activity?.resource ?? null, activity?.mode ?? null) as {message:string|null};
      expect(formatScriptProcessActivityV1(progress, { SEMIO_LANGUAGE: "de" })).toBe(german.message);
      expect(formatScriptProcessActivityV1(progress, { SEMIO_LANGUAGE: "de", LANG: "en" })).toBe(german.message);
      if (row.expected !== null) expect(german.message).not.toContain("remains active");
      const writes:string[]=[],spy=spyOn(process.stderr,"write").mockImplementation(((text:unknown)=>{writes.push(String(text));return true;}) as typeof process.stderr.write);
      try {
        await withFixtureRootEnvelopeV1(createScriptProcessEnvelope({version:1,owner:"process-progress-fixture",maximumElapsedMilliseconds:0},{},Date.now()),async invocation=>{
          requireIssuedScriptInvocationV1(invocation);
          await invocation.control.publish(progress);
          await invocation.control.yieldContinuation();
          requireIssuedScriptInvocationV1(invocation);
        });
      } finally { spy.mockRestore(); }
      expect(writes).toEqual([`[script] ${JSON.stringify(progress)}\n`,...(row.expected===null?[]:[`[script] ${row.expected}\n`])]);
    }
  } finally { database.close(); for (const [name, value] of Object.entries(saved)) if (value === undefined) delete process.env[name]; else process.env[name] = value; }
}

async function scenario1(){
 const ts=await import("typescript"),source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("process.ts",source,ts.ScriptTarget.Latest,true),names=["sourceProviderCounterV1","cacheScanActivityV1","toolingActivityV1","dependencyWorkActivityV1","selectionStageSlotV1","createScriptProcessProgressWriterV1"],definitions=tree.statements.filter((node):node is import("typescript").FunctionDeclaration=>ts.isFunctionDeclaration(node)&&names.includes(node.name?.text??""));expect(definitions).toHaveLength(names.length);
 const make=new Function("progressSchema","formatScriptProcessActivityV1",ts.transpileModule(definitions.map(node=>node.getText(tree)).join("\n")+";return createScriptProcessProgressWriterV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText)(contract,formatScriptProcessActivityV1),{const:_policy,...schema}=contract,validate=new Ajv({strict:true}).compile({...schema,$ref:"#/definitions/ProviderClockCases"}),db=new Database(":memory:");expect(validate(fixture.providerClockCases)).toBe(true);
 try{for(const row of fixture.providerClockCases){
  let now=0;const writes:string[]=[],writer=make((line:string)=>writes.push(line),{LANG:"en"},()=>now);
  const reset="(r.kind<>'provider' OR s.last_at IS NULL OR r.c<s.last_count OR r.at<s.last_clock OR r.elapsed<s.last_elapsed)",due="("+reset+" OR r.at-s.last_at>=?2)";
  const oracle=db.query(`WITH RECURSIVE r AS(SELECT CAST(key AS INTEGER)n,json_extract(value,'$.at')at,json_extract(value,'$.count')c,json_extract(value,'$.kind')kind,coalesce(json_extract(value,'$.elapsed'),json_extract(value,'$.at'))elapsed FROM json_each(?1)),s(n,last_at,last_count,last_clock,last_elapsed,pending,wire)AS(SELECT -1,NULL,NULL,NULL,NULL,NULL,'[]' UNION ALL SELECT r.n,CASE WHEN r.kind<>'provider' THEN NULL WHEN ${due} THEN r.at ELSE s.last_at END,r.c,r.at,r.elapsed,CASE WHEN ${due} THEN NULL ELSE r.n END,CASE WHEN ${due} THEN json_insert(CASE WHEN ${reset} AND s.pending IS NOT NULL THEN json_insert(s.wire,'$[#]',s.pending) ELSE s.wire END,'$[#]',r.n) ELSE s.wire END FROM s JOIN r ON r.n=s.n+1),last AS(SELECT * FROM s ORDER BY n DESC LIMIT 1),indices AS(SELECT CAST(key AS INTEGER)ord,value n FROM last,json_each(CASE WHEN pending IS NULL THEN wire ELSE json_insert(wire,'$[#]',pending) END))SELECT CASE WHEN r.kind='provider' THEN 'provider:'||r.c ELSE r.kind END event FROM indices JOIN r USING(n) ORDER BY indices.ord`).all(JSON.stringify(row.steps),contract.const.sourceProvider.minimumPublicationMilliseconds)as{event:string}[];
  expect(oracle.map(value=>value.event),row.name).toEqual(row.expected);
  for(const step of row.steps){now=step.at;writer.publish({owner:"provider-fixture",command:"repository:command",stage:step.kind==="complete"?"complete":"running",...(step.kind==="complete"?{}:{activity:{resource:step.kind==="provider"?"javascript-source-provider:"+step.count:"ordinary-progress",mode:"shared",elapsedMs:"elapsed" in step?step.elapsed:step.at}})});}writer.flush();
  const actual=writes.filter(line=>line.startsWith("[script] {")).map(line=>{const progress=JSON.parse(line.slice(9));return progress.stage==="complete"?"complete":progress.activity.resource.startsWith("javascript-source-provider:")?"provider:"+progress.activity.resource.split(":").at(-1):"other";});expect(actual,row.name).toEqual(row.expected);
 }}finally{db.close();}
}

async function scenario2(){
 const writes:string[]=[],primary=Object.freeze({providerPrimary:true}),spy=spyOn(process.stderr,"write").mockImplementation(((text:unknown)=>{writes.push(String(text));return true;})as typeof process.stderr.write);let callbacks=0,yields=0,checks=0,signal:AbortSignal|undefined;
 try{await expect(withFixtureRootEnvelopeV1(createScriptProcessEnvelope({version:1,owner:"provider-original",maximumElapsedMilliseconds:0},{fixture:"provider"},Date.now()),async invocation=>{
  signal=invocation.control.signal;const stop=new AbortController(),phase=createIssuedResourceControlV1(invocation,"provider-work",0,stop.signal);
  for(let count=0;count<5;count++){requireIssuedScriptInvocationV1(invocation);checks++;await phase.publish({resource:"javascript-source-provider:"+count,mode:"shared",elapsedMs:count});callbacks++;await phase.yieldContinuation();yields++;expect(invocation.control.signal).toBe(signal);}
  stop.abort(primary);await expect(phase.publish({resource:"javascript-source-provider:6",mode:"shared",elapsedMs:6})).rejects.toBe(primary);requireIssuedScriptInvocationV1(invocation);checks++;throw primary;
 })).rejects.toBe(primary);}finally{spy.mockRestore();}
 expect(callbacks).toBe(5);expect(yields).toBe(5);expect(checks).toBe(6);expect(signal?.aborted).toBe(false);const rows=writes.filter(line=>line.startsWith("[script] {")).map(line=>JSON.parse(line.slice(9)));expect(rows[0].activity.resource).toBe("javascript-source-provider:0");expect(rows.at(-1).activity.resource).toBe("javascript-source-provider:4");expect(rows.every(row=>row.owner==="provider-original")).toBe(true);
}

async function scenario3(){
 const policy=contract.const.sourceProvider,db=new Database(":memory:"),{const:_policy,...schema}=contract;expect(new Ajv({strict:true}).compile({...schema,$ref:"#/definitions/ParserCases"})(fixture.providerCases)).toBe(true);
 try{for(const row of fixture.providerCases){const text=row.resource.slice(policy.resourcePrefix.length),language=row.environment.LANG.startsWith("de")?"de":"en",oracle=db.query("select case when ?1=?2 and length(?3)>0 and ?3 not glob '*[^0-9]*' and (?3='0' or substr(?3,1,1) between '1' and '9') and cast(?3 as integer)<=?4 then replace(replace(?5,'{command}',?6),'{completed}',cast(cast(?3 as integer)as text)) else null end message").get(row.resource.slice(0,policy.resourcePrefix.length),policy.resourcePrefix,text,policy.maximumCompleted,policy.labels[language],row.command)as{message:string|null};expect(oracle.message,row.name).toBe(row.expected);const progress:ScriptProgress={owner:"provider-fixture",command:row.command,stage:"running",activity:{resource:row.resource,mode:row.mode as"shared",elapsedMs:row.elapsedMs}};expect(formatScriptProcessActivityV1(progress,row.environment),row.name).toBe(row.expected);}}finally{db.close();}
}


/** 🌐️ Renders bounded source work in the selected language without replacing its structured event. */
async function scenario4(){
 const declaration=contract.const.sourceAdmission,database=new Database(":memory:"),{const:_declaration,...caseSchema}=contract,validate=new Ajv({strict:true}).compile({...caseSchema,$ref:"#/definitions/SourceCases"});expect(validate(fixture.sourceCases)).toBe(true);
 try{for(const row of fixture.sourceCases){const progress:ScriptProgress={owner:"process-progress-fixture",command:"compiler",stage:"running",activity:{resource:row.resource,mode:"shared",elapsedMs:0}},payload=row.resource.slice(declaration.resourcePrefix.length);let independent:string|null=null;
 if(row.resource.length<=declaration.maximumResourceCharacters&&(database.query("select json_valid(?1) valid").get(payload)as{valid:number}).valid){const fields=["unit","units","readOperations","files","bytes"],valid=fields.map(name=>`json_type(?1,'$.${name}')='integer' and json_extract(?1,'$.${name}') between ${name==='unit'||name==='units'?1:0} and 9007199254740991`).join(" and "),admitted=database.query("select "+valid+" and json_type(?1,'$.version')='integer' and json_extract(?1,'$.version')=1 and (select count(*) from json_each(?1))=8 and json_extract(?1,'$.phase') in ('cfg','read','complete') and json_type(?1,'$.packageName')='text' and length(json_extract(?1,'$.packageName')) between 1 and 256 and json_extract(?1,'$.packageName') not glob '*[^A-Za-z0-9_-]*' and json_extract(?1,'$.unit')<=json_extract(?1,'$.units') and json_extract(?1,'$.files')<=json_extract(?1,'$.readOperations') valid").get(payload)as{valid:number};
  if(admitted.valid){const language=(database.query("select coalesce((select lower(substr(json_extract(?1,'$.'||value),1,2)) from json_each(?2) where lower(substr(json_extract(?1,'$.'||value),1,2)) in ('en','de') and (length(json_extract(?1,'$.'||value))=2 or substr(json_extract(?1,'$.'||value),3,1) in ('_','-','.','@')) order by cast(key as integer) limit 1),json_extract(?3,'$[0]')) value").get(JSON.stringify(row.environment),JSON.stringify(languageVariables),"[]")as{value:string}).value,labels=declaration.labels[language as "en"|"de"];
   independent=(database.query("select 'compiler · '||json_extract(?2,'$.phases.'||json_extract(?1,'$.phase'))||': '||json_extract(?1,'$.unit')||'/'||json_extract(?1,'$.units')||' '||json_extract(?1,'$.packageName')||' · '||json_extract(?1,'$.readOperations')||case when ?3='de' then ' Lesevorgänge · ' else ' reads · ' end||json_extract(?1,'$.files')||case when ?3='de' then ' Dateien · ' else ' files · ' end||json_extract(?1,'$.bytes')||case when ?3='de' then ' Bytes' else ' bytes' end value").get(payload,JSON.stringify(labels),language)as{value:string}).value;
  }
 }
 expect(independent,row.name).toBe(row.expected);expect(formatScriptProcessActivityV1(progress,row.environment),row.name).toBe(row.expected);
 const writes:string[]=[],before=Object.fromEntries(languageVariables.map(name=>[name,process.env[name]])),spy=spyOn(process.stderr,"write").mockImplementation(((text:unknown)=>{writes.push(String(text));return true;})as typeof process.stderr.write);
 try{for(const key of languageVariables)delete process.env[key];Object.assign(process.env,row.environment);await withFixtureRootEnvelopeV1(createScriptProcessEnvelope({version:1,owner:"source-progress-fixture",maximumElapsedMilliseconds:0},{fixture:"source-work"},Date.now()),async invocation=>{const signal=invocation.control.signal;await invocation.control.publish(progress);await invocation.control.yieldContinuation();requireIssuedScriptInvocationV1(invocation);expect(invocation.control.signal).toBe(signal);expect(signal.aborted).toBe(false);});}finally{spy.mockRestore();for(const[name,value]of Object.entries(before))if(value===undefined)delete process.env[name];else process.env[name]=value;}
 expect(writes,row.name).toEqual([`[script] ${JSON.stringify(progress)}\n`,...(row.expected===null?[]:[`[script] ${row.expected}\n`])]);
 }}finally{database.close();}
}


async function scenario5(){
 const declaration=contract.const.parserSource,locale=contract.const.sourceAdmission,database=new Database(":memory:"),{const:_declaration,...caseSchema}=contract,validate=new Ajv({strict:true}).compile({...caseSchema,$ref:"#/definitions/ParserCases"});expect(validate(fixture.parserCases)).toBe(true);expect(compileJsonSchemaSubset({...caseSchema,$ref:"#/definitions/ParserCases"}).validate(fixture.parserCases)).toEqual([]);
 try{for(const row of fixture.parserCases){
  const progress:ScriptProgress={owner:"process-progress-fixture",command:row.command,stage:"running",activity:{resource:row.resource,mode:row.mode as "shared"|"exclusive",elapsedMs:row.elapsedMs}},language=(database.query("select coalesce((select lower(substr(json_extract(?1,'$.'||value),1,2)) from json_each(?2) where lower(substr(json_extract(?1,'$.'||value),1,2)) in ('en','de') and (length(json_extract(?1,'$.'||value))=2 or substr(json_extract(?1,'$.'||value),3,1) in ('_','-','.','@')) order by cast(key as integer) limit 1),json_extract(?3,'$[0]')) value").get(JSON.stringify(row.environment),JSON.stringify(languageVariables),"[]")as{value:"en"|"de"}).value;
  const oracle=database.query("WITH raw AS (SELECT substr(?1,length(?2)+1) tail),selected AS (SELECT substr(tail,1,instr(tail,':')-1) operation,substr(tail,instr(tail,':')+1) completed FROM raw) SELECT CASE WHEN substr(?1,1,length(?2))=?2 AND length(?1)<=?3 AND length(?4) BETWEEN 1 AND ?5 AND ?4 NOT GLOB '*[^A-Za-z0-9:_/.-]*' AND ?6='shared' AND ?7=0 AND length(completed) BETWEEN 1 AND 16 AND substr(completed,1,1) BETWEEN '1' AND '9' AND completed NOT GLOB '*[^0-9]*' AND CAST(completed AS INTEGER) BETWEEN 1 AND ?8 AND (SELECT value FROM json_each(?9,'$.operations') WHERE key=selected.operation) IS NOT NULL THEN ?4||' · '||(SELECT value FROM json_each(?9,'$.operations') WHERE key=selected.operation)||': '||CAST(completed AS INTEGER)||' '||json_extract(?9,'$.units') ELSE NULL END message FROM selected").get(row.resource,declaration.resourcePrefix,declaration.maximumResourceCharacters,row.command,declaration.maximumCommandCharacters,row.mode,row.elapsedMs,declaration.maximumCompleted,JSON.stringify(declaration.labels[language]))as{message:string|null};
  expect(oracle.message,row.name).toBe(row.expected);expect(formatScriptProcessActivityV1(progress,row.environment),row.name).toBe(row.expected);
  const writes:string[]=[],before=Object.fromEntries(languageVariables.map(name=>[name,process.env[name]])),spy=spyOn(process.stderr,"write").mockImplementation(((text:unknown)=>{writes.push(String(text));return true;})as typeof process.stderr.write);
  try{for(const name of languageVariables)delete process.env[name];Object.assign(process.env,row.environment);await withFixtureRootEnvelopeV1(createScriptProcessEnvelope({version:1,owner:"parser-progress-fixture",maximumElapsedMilliseconds:0},{fixture:"parser-work"},Date.now()),async invocation=>{const signal=invocation.control.signal;await invocation.control.publish(progress);await invocation.control.yieldContinuation();requireIssuedScriptInvocationV1(invocation);expect(invocation.control.signal).toBe(signal);expect(signal.aborted).toBe(false);});}finally{spy.mockRestore();for(const[name,value]of Object.entries(before))if(value===undefined)delete process.env[name];else process.env[name]=value;}
  expect(writes,row.name).toEqual([`[script] ${JSON.stringify(progress)}\n`,...(row.expected===null?[]:[`[script] ${row.expected}\n`])]);
 }}finally{database.close();}
}


async function scenario6(){
 const declaration=contract.const.queueWait,database=new Database(":memory:"),{const:_declaration,...caseSchema}=contract,validate=new Ajv({strict:true}).compile({...caseSchema,$ref:"#/definitions/QueueCases"});
 expect(validate(fixture.queueHolderCases)).toBe(true);
 try{for(const row of fixture.queueHolderCases){
  const language=noticeLanguagesV1(["en","de"] as const,row.environment)[0]!,labels=declaration.labels[language],payload=row.resource.slice(declaration.resourcePrefix.length);
  const oracle=database.query("SELECT CASE WHEN json_valid(?1) AND ((json_extract(?1,'$.holderDone') IS NULL)=(json_extract(?1,'$.holderTotal') IS NULL)) AND json_extract(?1,'$.holderState') IN ('progressing','silent','stuck','stale','unknown') THEN replace(replace(replace(replace(replace(replace(replace(replace(json_extract(?2,'$.template'),'{command}',?3),'{resource}',json_extract(?1,'$.resource')),'{mode}',json_extract(?2,'$.modes.'||?4)),'{position}',json_extract(?1,'$.position')),'{queued}',json_extract(?1,'$.queued')),'{holderPid}',json_extract(?1,'$.holderPid')),'{holderMode}',json_extract(?2,'$.modes.'||json_extract(?1,'$.holderMode'))),'{holderSeconds}',json_extract(?1,'$.holderSeconds')) || replace(replace(replace(json_extract(?2,'$.holder'),'{state}',json_extract(?2,'$.states.'||json_extract(?1,'$.holderState'))),'{progress}',CASE WHEN json_extract(?1,'$.holderPhase') IS NULL THEN '' WHEN json_extract(?1,'$.holderDone') IS NULL THEN replace(json_extract(?2,'$.holderPhase'),'{phase}',json_extract(?1,'$.holderPhase')) ELSE replace(replace(replace(json_extract(?2,'$.holderProgress'),'{phase}',json_extract(?1,'$.holderPhase')),'{done}',json_extract(?1,'$.holderDone')),'{total}',json_extract(?1,'$.holderTotal')) END),'{eta}',CASE WHEN json_extract(?1,'$.holderEtaMinutes') IS NULL THEN '' ELSE replace(json_extract(?2,'$.holderEta'),'{minutes}',json_extract(?1,'$.holderEtaMinutes')) END) ELSE NULL END message").get(payload,JSON.stringify(labels),row.command,row.mode)as{message:string|null};
  const known=['progressing','silent','stuck','stale','unknown'].includes(JSON.parse(payload).holderState);
  expect(known?oracle.message:null,row.name).toBe(row.expected);
  expect(formatScriptProcessActivityV1({owner:"process-progress-fixture",command:row.command,stage:"running",activity:{resource:row.resource,mode:row.mode as "shared"|"exclusive",elapsedMs:row.elapsedMs}},row.environment),row.name).toBe(row.expected);
 }}finally{database.close();}
}

async function scenario7(){
 const declaration=contract.const.queueWait,locale=contract.const.sourceAdmission,database=new Database(":memory:"),{const:_declaration,...caseSchema}=contract,validate=new Ajv({strict:true}).compile({...caseSchema,$ref:"#/definitions/QueueCases"});expect(validate(fixture.queueCases)).toBe(true);expect(compileJsonSchemaSubset({...caseSchema,$ref:"#/definitions/QueueCases"}).validate(fixture.queueCases)).toEqual([]);
 try{for(const row of fixture.queueCases){
  const progress:ScriptProgress={owner:"process-progress-fixture",command:row.command,stage:"running",activity:{resource:row.resource,mode:row.mode as "shared"|"exclusive",elapsedMs:row.elapsedMs}},language=(database.query("select coalesce((select lower(substr(json_extract(?1,'$.'||value),1,2)) from json_each(?2) where lower(substr(json_extract(?1,'$.'||value),1,2)) in ('en','de') and (length(json_extract(?1,'$.'||value))=2 or substr(json_extract(?1,'$.'||value),3,1) in ('_','-','.','@')) order by cast(key as integer) limit 1),json_extract(?3,'$[0]')) value").get(JSON.stringify(row.environment),JSON.stringify(languageVariables),"[]")as{value:"en"|"de"}).value,payload=row.resource.slice(declaration.resourcePrefix.length),labels=declaration.labels[language];
  const oracle=database.query("SELECT CASE WHEN substr(?1,1,length(?2))=?2 AND length(?1)<=?3 AND length(?4) BETWEEN 1 AND ?5 AND ?4 NOT GLOB '*[^A-Za-z0-9:_/.-]*' AND ?6=0 AND json_valid(?7) AND json_type(?7)='object' AND (SELECT count(*) FROM json_each(?7))=7 AND json_type(?7,'$.version')='integer' AND json_extract(?7,'$.version')=1 AND json_type(?7,'$.position')='integer' AND json_extract(?7,'$.position') BETWEEN 2 AND 999999 AND json_type(?7,'$.queued')='integer' AND json_extract(?7,'$.queued') BETWEEN 2 AND 999999 AND json_extract(?7,'$.position')<=json_extract(?7,'$.queued') AND json_extract(?7,'$.holderMode') IN ('shared','exclusive') AND json_type(?7,'$.holderPid')='integer' AND json_extract(?7,'$.holderPid') BETWEEN 1 AND 9999999999 AND json_type(?7,'$.holderSeconds')='integer' AND json_extract(?7,'$.holderSeconds') BETWEEN 0 AND 31536000 AND json_type(?7,'$.resource')='text' AND length(json_extract(?7,'$.resource')) BETWEEN 1 AND 401 AND ?8 IN ('shared','exclusive') THEN replace(replace(replace(replace(replace(replace(replace(replace(json_extract(?9,'$.template'),'{command}',?4),'{resource}',json_extract(?7,'$.resource')),'{mode}',json_extract(?9,'$.modes.'||?8)),'{position}',json_extract(?7,'$.position')),'{queued}',json_extract(?7,'$.queued')),'{holderPid}',json_extract(?7,'$.holderPid')),'{holderMode}',json_extract(?9,'$.modes.'||json_extract(?7,'$.holderMode'))),'{holderSeconds}',json_extract(?7,'$.holderSeconds')) ELSE NULL END message").get(row.resource,declaration.resourcePrefix,declaration.maximumResourceCharacters,row.command,declaration.maximumCommandCharacters,row.elapsedMs,payload,row.mode,JSON.stringify(labels))as{message:string|null};
  expect(oracle.message,row.name).toBe(row.expected);expect(formatScriptProcessActivityV1(progress,row.environment),row.name).toBe(row.expected);
  const writes:string[]=[],before=Object.fromEntries(languageVariables.map(name=>[name,process.env[name]])),spy=spyOn(process.stderr,"write").mockImplementation(((text:unknown)=>{writes.push(String(text));return true;})as typeof process.stderr.write);
  try{for(const name of languageVariables)delete process.env[name];Object.assign(process.env,row.environment);await withFixtureRootEnvelopeV1(createScriptProcessEnvelope({version:1,owner:"queue-progress-fixture",maximumElapsedMilliseconds:0},{fixture:"queue-wait"},Date.now()),async invocation=>{const signal=invocation.control.signal;await invocation.control.publish(progress);await invocation.control.yieldContinuation();requireIssuedScriptInvocationV1(invocation);expect(invocation.control.signal).toBe(signal);expect(signal.aborted).toBe(false);});}finally{spy.mockRestore();for(const[name,value]of Object.entries(before))if(value===undefined)delete process.env[name];else process.env[name]=value;}
  expect(writes,row.name).toEqual([`[script] ${JSON.stringify(progress)}\n`,...(row.expected===null?[]:[`[script] ${row.expected}\n`])]);
 }}finally{database.close();}
}

async function scenario8(){
 const ts=await import("typescript"),source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("process.ts",source,ts.ScriptTarget.Latest,true),names=["sourceProviderCounterV1","cacheScanActivityV1","toolingActivityV1","dependencyWorkActivityV1","selectionStageSlotV1","createScriptProcessProgressWriterV1"],definitions=tree.statements.filter((node):node is import("typescript").FunctionDeclaration=>ts.isFunctionDeclaration(node)&&names.includes(node.name?.text??""));expect(definitions).toHaveLength(names.length);
 const make=new Function("progressSchema","formatScriptProcessActivityV1",ts.transpileModule(definitions.map(node=>node.getText(tree)).join("\n")+";return createScriptProcessProgressWriterV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText)(contract,formatScriptProcessActivityV1),{const:_policy,...schema}=contract,db=new Database(":memory:");expect(new Ajv({strict:true}).compile({...schema,$ref:"#/definitions/CacheClockCases"})(fixture.cacheClockCases)).toBe(true);
 try{for(const row of fixture.cacheClockCases){
  const due="(r.kind NOT IN ('cache','provider') OR r.valid=0 OR s.last_at IS NULL OR r.identity<>s.identity OR r.at<s.clock OR r.elapsed<s.elapsed OR r.at-s.last_at>=?2)",flush="(r.kind NOT IN ('cache','provider') OR r.valid=0 OR r.identity<>s.identity OR r.at<s.clock OR r.elapsed<s.elapsed)",oracle=db.query(
   "WITH RECURSIVE r AS(SELECT CAST(key AS INTEGER)n,json_extract(value,'$.at')at,json_extract(value,'$.elapsed')elapsed,json_extract(value,'$.kind')kind,CASE WHEN json_extract(value,'$.kind')='cache' THEN json_extract(value,'$.path') ELSE json_extract(value,'$.kind') END identity,CASE WHEN json_extract(value,'$.kind')='provider' OR substr(json_extract(value,'$.path'),1,1)='/' THEN 1 ELSE 0 END valid FROM json_each(?1)),s(n,last_at,clock,elapsed,identity,pending,wire) AS(SELECT -1,NULL,NULL,NULL,NULL,NULL,'[]' UNION ALL SELECT r.n,CASE WHEN r.valid=0 OR r.kind NOT IN ('cache','provider') THEN NULL WHEN "+due+" THEN r.at ELSE s.last_at END,r.at,r.elapsed,r.identity,CASE WHEN "+due+" THEN NULL ELSE r.n END,CASE WHEN "+due+" THEN json_insert(CASE WHEN "+flush+" AND s.pending IS NOT NULL THEN json_insert(s.wire,'$[#]',s.pending) ELSE s.wire END,'$[#]',r.n) ELSE s.wire END FROM s JOIN r ON r.n=s.n+1),last AS(SELECT * FROM s ORDER BY n DESC LIMIT 1) SELECT value n FROM last,json_each(CASE WHEN pending IS NULL THEN wire ELSE json_insert(wire,'$[#]',pending) END)"
  ).all(JSON.stringify(row.steps),contract.const.cacheScan.minimumPublicationMilliseconds)as{n:number}[];expect(oracle.map(r=>r.n),row.name).toEqual(row.expected);
  let now=0;const writes:string[]=[],writer=make((line:string)=>writes.push(line),{LANG:"en"},()=>now),events=row.steps.map((step,index)=>({owner:"cache-fixture",command:"compiler",stage:step.kind==="complete"?"complete":"running",...(step.kind==="complete"?{}:{activity:{resource:step.kind==="cache"?"cache-scan:"+step.path:step.kind==="provider"?"javascript-source-provider:"+index:"ordinary",mode:"shared",elapsedMs:step.elapsed}})}));for(const[index,step]of row.steps.entries()){now=step.at;writer.publish(events[index]);}writer.flush();expect(writes.filter(line=>line.startsWith("[script] {")).map(line=>JSON.parse(line.slice(9))),row.name).toEqual(row.expected.map(index=>events[index]));
 }}finally{db.close();}
}

async function scenario9(){
 const policy=contract.const.cacheScan,db=new Database(":memory:"),{const:_policy,...schema}=contract;expect(new Ajv({strict:true}).compile({...schema,$ref:"#/definitions/ParserCases"})(fixture.cacheCases)).toBe(true);
 try{for(const row of fixture.cacheCases){const name=row.resource.slice(policy.resourcePrefix.length),language=noticeLanguagesV1(["en","de"] as const,row.environment)[0]!,oracle=db.query("SELECT CASE WHEN substr(?1,1,length(?2))=?2 AND length(?3)<=?4 AND (substr(?3,1,1)='/' OR substr(?3,2,1)=':' AND instr(?5,substr(?3,3,1))>0) AND NOT EXISTS(SELECT 1 FROM json_each(?6) WHERE instr(?3,char(value))>0) AND ?7='shared' AND ?8 BETWEEN 0 AND ?9 THEN replace(replace(replace(?10,'{command}',?11),'{path}',?3),'{seconds}',cast(round(?8/1000.0)as integer)) ELSE NULL END message").get(row.resource,policy.resourcePrefix,name,policy.maximumPathCharacters,"/\\",JSON.stringify([...Array.from({length:32},(_,i)=>i),127]),row.mode,row.elapsedMs,policy.maximumElapsedMilliseconds,policy.labels[language],row.command)as{message:string|null};expect(oracle.message,row.name).toBe(row.expected);expect(formatScriptProcessActivityV1({owner:"cache-fixture",command:row.command,stage:"running",activity:{resource:row.resource,mode:row.mode as"shared",elapsedMs:row.elapsedMs}},row.environment),row.name).toBe(row.expected);}}finally{db.close();}
}

async function scenario10(){
 for(const rejectFlush of [false,true]){const nowSpy=spyOn(performance,"now").mockReturnValue(0),writes:string[]=[],primary=Object.freeze({cachePrimary:true}),presentation=Object.freeze({presentation:true}),spy=spyOn(process.stderr,"write").mockImplementation(((text:unknown)=>{const value=String(text);writes.push(value);if(rejectFlush&&value.includes('"elapsedMs":4'))throw presentation;return true;})as typeof process.stderr.write);let callbacks=0,yields=0,checks=0;
 try{await expect(withFixtureRootEnvelopeV1(createScriptProcessEnvelope({version:1,owner:"cache-original",maximumElapsedMilliseconds:0},{fixture:"cache-scan"},Date.now()),async original=>{const signal=original.control.signal,stop=new AbortController(),phase=createIssuedResourceControlV1(original,"cache-work",0,stop.signal);for(let index=0;index<5;index++){requireIssuedScriptInvocationV1(original);checks++;await phase.publish({resource:"cache-scan:/repo/.cache/b/r/m/b/p",mode:"shared",elapsedMs:index});callbacks++;await phase.yieldContinuation();yields++;expect(original.control.signal).toBe(signal);}stop.abort(primary);await expect(phase.publish({resource:"cache-scan:/repo/.cache/b/r/m/b/p",mode:"shared",elapsedMs:6})).rejects.toBe(primary);requireIssuedScriptInvocationV1(original);checks++;throw primary;})).rejects.toBe(primary);}finally{spy.mockRestore();nowSpy.mockRestore();}expect(callbacks).toBe(5);expect(yields).toBe(5);expect(checks).toBe(6);const rows=writes.filter(line=>line.startsWith("[script] {")).map(line=>JSON.parse(line.slice(9)));expect(rows[0].activity.elapsedMs).toBe(0);expect(rows.at(-1).activity.elapsedMs).toBe(4);
 }
}

async function scenario11(){
 const ts=await import("typescript"),source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("process.ts",source,ts.ScriptTarget.Latest,true),names=["sourceProviderCounterV1","cacheScanActivityV1","toolingActivityV1","dependencyWorkActivityV1","selectionStageSlotV1","createScriptProcessProgressWriterV1"],definitions=tree.statements.filter((node):node is import("typescript").FunctionDeclaration=>ts.isFunctionDeclaration(node)&&names.includes(node.name?.text??""));expect(definitions).toHaveLength(names.length);
 const make=new Function("progressSchema","formatScriptProcessActivityV1",ts.transpileModule(definitions.map(node=>node.getText(tree)).join("\n")+";return createScriptProcessProgressWriterV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText)(contract,formatScriptProcessActivityV1),{const:_policy,...schema}=contract,db=new Database(":memory:");expect(new Ajv({strict:true}).compile({...schema,$ref:"#/definitions/CacheClockCases"})(fixture.deleteClockCases)).toBe(true);
 try{for(const row of fixture.deleteClockCases){
  const due="(r.kind NOT IN ('cache','provider','delete') OR r.valid=0 OR s.last_at IS NULL OR r.identity<>s.identity OR r.at<s.clock OR (r.kind<>'delete' AND r.elapsed<s.elapsed) OR r.at-s.last_at>=?2)",flush="(r.kind NOT IN ('cache','provider','delete') OR r.valid=0 OR r.identity<>s.identity OR r.at<s.clock OR (r.kind<>'delete' AND r.elapsed<s.elapsed))",oracle=db.query(
   "WITH RECURSIVE r AS(SELECT CAST(key AS INTEGER)n,json_extract(value,'$.at')at,json_extract(value,'$.elapsed')elapsed,json_extract(value,'$.kind')kind,CASE WHEN json_extract(value,'$.kind') IN ('cache','delete') THEN json_extract(value,'$.kind')||':'||json_extract(value,'$.path') ELSE json_extract(value,'$.kind') END identity,CASE WHEN json_extract(value,'$.kind')='provider' OR substr(json_extract(value,'$.path'),1,1)='/' THEN 1 ELSE 0 END valid FROM json_each(?1)),s(n,last_at,clock,elapsed,identity,pending,wire) AS(SELECT -1,NULL,NULL,NULL,NULL,NULL,'[]' UNION ALL SELECT r.n,CASE WHEN r.valid=0 OR r.kind NOT IN ('cache','provider','delete') THEN NULL WHEN "+due+" THEN r.at ELSE s.last_at END,r.at,r.elapsed,r.identity,CASE WHEN "+due+" THEN NULL ELSE r.n END,CASE WHEN "+due+" THEN json_insert(CASE WHEN "+flush+" AND s.pending IS NOT NULL THEN json_insert(s.wire,'$[#]',s.pending) ELSE s.wire END,'$[#]',r.n) ELSE s.wire END FROM s JOIN r ON r.n=s.n+1),last AS(SELECT * FROM s ORDER BY n DESC LIMIT 1) SELECT value n FROM last,json_each(CASE WHEN pending IS NULL THEN wire ELSE json_insert(wire,'$[#]',pending) END)"
  ).all(JSON.stringify(row.steps),contract.const.cacheScan.minimumPublicationMilliseconds)as{n:number}[];expect(oracle.map(r=>r.n),row.name).toEqual(row.expected);
  let now=0;const writes:string[]=[],writer=make((line:string)=>writes.push(line),{LANG:"en"},()=>now),events=row.steps.map((step,index)=>({owner:"cache-fixture",command:"compiler",stage:step.kind==="complete"?"complete":"running",...(step.kind==="complete"?{}:{activity:{resource:step.kind==="delete"?"cache-delete:"+step.path:step.kind==="cache"?"cache-scan:"+step.path:step.kind==="provider"?"javascript-source-provider:"+index:"ordinary",mode:step.kind==="delete"?"exclusive":"shared",elapsedMs:step.elapsed}})}));for(const[index,step]of row.steps.entries()){now=step.at;writer.publish(events[index]);}writer.flush();expect(writes.filter(line=>line.startsWith("[script] {")).map(line=>JSON.parse(line.slice(9))),row.name).toEqual(row.expected.map(index=>events[index]));
 }}finally{db.close();}
}

async function scenario12(){
 const policy=contract.const.cacheDelete,db=new Database(":memory:"),{const:_policy,...schema}=contract;expect(new Ajv({strict:true}).compile({...schema,$ref:"#/definitions/ParserCases"})(fixture.deleteCases)).toBe(true);
 try{for(const row of fixture.deleteCases){const name=row.resource.slice(policy.resourcePrefix.length),language=noticeLanguagesV1(["en","de"] as const,row.environment)[0]!,oracle=db.query("SELECT CASE WHEN substr(?1,1,length(?2))=?2 AND length(?3)<=?4 AND (substr(?3,1,1)='/' OR substr(?3,2,1)=':' AND instr(?5,substr(?3,3,1))>0) AND NOT EXISTS(SELECT 1 FROM json_each(?6) WHERE instr(?3,char(value))>0) AND ?7='exclusive' AND ?8 BETWEEN 0 AND ?9 THEN replace(replace(replace(?10,'{command}',?11),'{path}',?3),'{seconds}',cast(round(?8/1000.0)as integer)) ELSE NULL END message").get(row.resource,policy.resourcePrefix,name,policy.maximumPathCharacters,"/\\",JSON.stringify([...Array.from({length:32},(_,i)=>i),127]),row.mode,row.elapsedMs,policy.maximumElapsedMilliseconds,policy.labels[language],row.command)as{message:string|null};expect(oracle.message,row.name).toBe(row.expected);expect(formatScriptProcessActivityV1({owner:"cache-fixture",command:row.command,stage:"running",activity:{resource:row.resource,mode:row.mode as"shared"|"exclusive",elapsedMs:row.elapsedMs}},row.environment),row.name).toBe(row.expected);}}finally{db.close();}
}

async function scenario13(){
 for(const rejectFlush of [false,true]){const nowSpy=spyOn(performance,"now").mockReturnValue(0),writes:string[]=[],primary=Object.freeze({cachePrimary:true}),presentation=Object.freeze({presentation:true}),spy=spyOn(process.stderr,"write").mockImplementation(((text:unknown)=>{const value=String(text);writes.push(value);if(rejectFlush&&value.includes('"elapsedMs":4'))throw presentation;return true;})as typeof process.stderr.write);let callbacks=0,yields=0,checks=0;
 try{await expect(withFixtureRootEnvelopeV1(createScriptProcessEnvelope({version:1,owner:"cache-original",maximumElapsedMilliseconds:0},{fixture:"cache-scan"},Date.now()),async original=>{const signal=original.control.signal,stop=new AbortController(),phase=createIssuedResourceControlV1(original,"cache-work",0,stop.signal);for(let index=0;index<5;index++){requireIssuedScriptInvocationV1(original);checks++;await phase.publish({resource:"cache-delete:/repo/.cache/b/r/m/b/p",mode:"exclusive",elapsedMs:[30,1,0,8,4][index]!});callbacks++;await phase.yieldContinuation();yields++;expect(original.control.signal).toBe(signal);}stop.abort(primary);await expect(phase.publish({resource:"cache-delete:/repo/.cache/b/r/m/b/p",mode:"exclusive",elapsedMs:6})).rejects.toBe(primary);requireIssuedScriptInvocationV1(original);checks++;throw primary;})).rejects.toBe(primary);}finally{spy.mockRestore();nowSpy.mockRestore();}expect(callbacks).toBe(5);expect(yields).toBe(5);expect(checks).toBe(6);const rows=writes.filter(line=>line.startsWith("[script] {")).map(line=>JSON.parse(line.slice(9)));expect(rows[0].activity.elapsedMs).toBe(30);expect(rows.at(-1).activity.elapsedMs).toBe(4);expect(writes.some(line=>Object.values(contract.const.cacheDelete.labels).some(template=>line===`[script] ${template.replace("{command}","cache-work").replace("{path}","/repo/.cache/b/r/m/b/p")}\n`))).toBe(true);
 }
}

async function scenario14(){
 const ts=await import("typescript"),source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("process.ts",source,ts.ScriptTarget.Latest,true),names=["sourceProviderCounterV1","cacheScanActivityV1","toolingActivityV1","dependencyWorkActivityV1","selectionStageSlotV1","createScriptProcessProgressWriterV1"],definitions=tree.statements.filter((node):node is import("typescript").FunctionDeclaration=>ts.isFunctionDeclaration(node)&&names.includes(node.name?.text??""));expect(definitions).toHaveLength(names.length);
 const make=new Function("progressSchema","formatScriptProcessActivityV1",ts.transpileModule(definitions.map(node=>node.getText(tree)).join("\n")+";return createScriptProcessProgressWriterV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText)(contract,formatScriptProcessActivityV1),{const:_policy,...schema}=contract,db=new Database(":memory:");expect(new Ajv({strict:true}).compile({...schema,$ref:"#/definitions/ToolingClockCases"})(fixture.toolingClockCases)).toBe(true);
 try{for(const row of fixture.toolingClockCases){
  const due="(r.valid=0 OR s.last_at IS NULL OR r.resource<>s.identity OR r.at<s.clock OR r.at-s.last_at>=?4)",flush="(r.valid=0 OR r.resource<>s.identity OR r.at<s.clock)",oracle=db.query(
   "WITH RECURSIVE raw AS(SELECT CAST(key AS INTEGER)n,json_extract(value,'$.at')at,json_extract(value,'$.resource')resource,json_extract(value,'$.kind')kind FROM json_each(?1)),r AS(SELECT *,CASE WHEN kind='tooling' AND (resource IN(SELECT value FROM json_each(?2)) OR substr(resource,1,length(?3))=?3 AND length(substr(resource,length(?3)+1))<=?5 AND (substr(resource,length(?3)+1,1)='/' OR substr(resource,length(?3)+2,1)=':' AND substr(resource,length(?3)+3,1) IN('/',char(92))) AND substr(resource,-65,1) IN('/',char(92)) AND length(substr(resource,-64))=64 AND substr(resource,-64) NOT GLOB '*[^0-9a-f]*' AND NOT EXISTS(SELECT 1 FROM json_each(?6) WHERE instr(resource,char(value))>0)) THEN 1 ELSE 0 END valid FROM raw),s(n,last_at,clock,identity,pending,wire)AS(SELECT -1,NULL,NULL,NULL,NULL,'[]' UNION ALL SELECT r.n,CASE WHEN r.valid=0 THEN NULL WHEN "+due+" THEN r.at ELSE s.last_at END,r.at,r.resource,CASE WHEN "+due+" THEN NULL ELSE r.n END,CASE WHEN "+due+" THEN json_insert(CASE WHEN "+flush+" AND s.pending IS NOT NULL THEN json_insert(s.wire,'$[#]',s.pending) ELSE s.wire END,'$[#]',r.n) ELSE s.wire END FROM s JOIN r ON r.n=s.n+1),last AS(SELECT * FROM s ORDER BY n DESC LIMIT 1)SELECT value n FROM last,json_each(CASE WHEN pending IS NULL THEN wire ELSE json_insert(wire,'$[#]',pending) END)"
  ).all(JSON.stringify(row.steps),JSON.stringify(contract.const.tooling.resources),contract.const.tooling.namespacePrefix,contract.const.tooling.minimumPublicationMilliseconds,contract.const.tooling.maximumPathCharacters,JSON.stringify([...Array.from({length:32},(_,i)=>i),127]))as{n:number}[];expect(oracle.map(r=>r.n),row.name).toEqual(row.expected);
  let now=0;const writes:string[]=[],writer=make((line:string)=>writes.push(line),{LANG:"en"},()=>now),events=row.steps.map(step=>({owner:"tooling-fixture",command:"build",stage:step.kind==="complete"?"complete":"running",...(step.kind==="complete"?{}:{activity:{resource:step.resource,mode:"shared",elapsedMs:step.elapsed}})}));for(const[index,step]of row.steps.entries()){now=step.at;writer.publish(events[index]);}writer.flush();expect(writes.filter(line=>line.startsWith("[script] {")).map(line=>JSON.parse(line.slice(9))),row.name).toEqual(row.expected.map(index=>events[index]));
 }}finally{db.close();}
}

async function scenario15(){
 const policy=contract.const.tooling,db=new Database(":memory:"),{const:_policy,...schema}=contract;expect(new Ajv({strict:true}).compile({...schema,$ref:"#/definitions/ParserCases"})(fixture.toolingCases)).toBe(true);
 try{for(const row of fixture.toolingCases){const language=noticeLanguagesV1(["en","de"] as const,row.environment)[0]!,oracle=db.query("WITH admitted AS(SELECT CASE WHEN ?1 IN(SELECT value FROM json_each(?2)) THEN ?1 WHEN substr(?1,1,length(?3))=?3 AND length(substr(?1,length(?3)+1))<=?4 AND (substr(?1,length(?3)+1,1)='/' OR substr(?1,length(?3)+2,1)=':' AND substr(?1,length(?3)+3,1) IN('/',char(92))) AND substr(?1,-65,1) IN('/',char(92)) AND length(substr(?1,-64))=64 AND substr(?1,-64) NOT GLOB '*[^0-9a-f]*' AND NOT EXISTS(SELECT 1 FROM json_each(?5) WHERE instr(?1,char(value))>0) THEN 'namespace' ELSE NULL END key)SELECT CASE WHEN ?6='shared' AND ?7 BETWEEN 0 AND ?8 THEN replace((SELECT value FROM json_each(?9) WHERE json_each.key=admitted.key),'{command}',?10) ELSE NULL END message FROM admitted").get(row.resource,JSON.stringify(policy.resources),policy.namespacePrefix,policy.maximumPathCharacters,JSON.stringify([...Array.from({length:32},(_,i)=>i),127]),row.mode,row.elapsedMs,policy.maximumElapsedMilliseconds,JSON.stringify(policy.labels[language]),row.command)as{message:string|null};expect(oracle.message,row.name).toBe(row.expected);expect(formatScriptProcessActivityV1({owner:"tooling-fixture",command:row.command,stage:"running",activity:{resource:row.resource,mode:row.mode as"shared"|"exclusive",elapsedMs:row.elapsedMs}},row.environment),row.name).toBe(row.expected);}}finally{db.close();}
}

async function scenario16(){
 for(const rejectFlush of [false,true]){const nowSpy=spyOn(performance,"now").mockReturnValue(0),writes:string[]=[],primary=Object.freeze({toolingPrimary:true}),presentation=Object.freeze({presentation:true}),spy=spyOn(process.stderr,"write").mockImplementation(((text:unknown)=>{const value=String(text);writes.push(value);if(rejectFlush&&value.includes('"elapsedMs":4'))throw presentation;return true;})as typeof process.stderr.write);let callbacks=0,yields=0,checks=0;
 try{await expect(withFixtureRootEnvelopeV1(createScriptProcessEnvelope({version:1,owner:"tooling-original",maximumElapsedMilliseconds:0},{fixture:"tooling-progress"},Date.now()),async original=>{const signal=original.control.signal,stop=new AbortController(),phase=createIssuedResourceControlV1(original,"tooling-work",0,stop.signal);for(let index=0;index<5;index++){requireIssuedScriptInvocationV1(original);checks++;await phase.publish({resource:"nx:source-verification",mode:"shared",elapsedMs:[30,1,0,8,4][index]!});callbacks++;await phase.yieldContinuation();yields++;expect(original.control.signal).toBe(signal);}stop.abort(primary);await expect(phase.publish({resource:"nx:source-verification",mode:"shared",elapsedMs:6})).rejects.toBe(primary);requireIssuedScriptInvocationV1(original);checks++;throw primary;})).rejects.toBe(primary);}finally{spy.mockRestore();nowSpy.mockRestore();}expect(callbacks).toBe(5);expect(yields).toBe(5);expect(checks).toBe(6);const rows=writes.filter(line=>line.startsWith("[script] {")).map(line=>JSON.parse(line.slice(9)));expect(rows[0].activity.elapsedMs).toBe(30);expect(rows.at(-1).activity.elapsedMs).toBe(4);expect(writes.some(line=>line==="[script] tooling-work · Verifying build tools\n"||line==="[script] tooling-work · Build-Werkzeuge prüfen\n")).toBe(true);
 }
}


async function scenario17(){
 const ts=await import("typescript"),source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("process.ts",source,ts.ScriptTarget.Latest,true),names=["sourceProviderCounterV1","cacheScanActivityV1","toolingActivityV1","dependencyWorkActivityV1","selectionStageSlotV1","createScriptProcessProgressWriterV1"],definitions=tree.statements.filter((node):node is import("typescript").FunctionDeclaration=>ts.isFunctionDeclaration(node)&&names.includes(node.name?.text??""));expect(definitions).toHaveLength(names.length);
 const make=new Function("progressSchema","formatScriptProcessActivityV1",ts.transpileModule(definitions.map(node=>node.getText(tree)).join("\n")+";return createScriptProcessProgressWriterV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText)(contract,formatScriptProcessActivityV1),{const:_policy,...schema}=contract,caseSchema={...schema,$ref:"#/definitions/DependencyWorkCases"},policy=contract.const.dependencyWork;
 expect(new Ajv({strict:true}).compile(caseSchema)(fixture.dependencyWorkCases)).toBe(true);expect(compileJsonSchemaSubset(caseSchema).validate(fixture.dependencyWorkCases)).toEqual([]);expect(policy.slots).toHaveLength(policy.maximumPendingRows);expect(new Set(policy.slots.map(slot=>slot.id)).size).toBe(policy.maximumPendingRows);expect(policy.maximumObservationRank).toBe(policy.maximumPendingRows-1);
 for(const row of fixture.dependencyWorkCases){
  let now=0,attempts=0;const writes:string[]=[],thrown:number[]=[],after:number[]=[],failure=Object.freeze({presentation:row.name}),writer=make((line:string)=>{writes.push(line);if(++attempts===row.failWrite)throw failure;},{LANG:"en_US.UTF-8"},()=>now);
  for(const[index,step]of row.steps.entries()){try{if(step.kind==="flush")writer.flush();else{now=Number(step.at);writer.publish(step.progress as ScriptProgress);}}catch(error){expect(error,row.name).toBe(failure);thrown.push(index);}after.push(writes.filter(line=>line.startsWith("[script] {")).length);}
  expect(thrown,row.name).toEqual(row.throws);expect(after,row.name).toEqual(row.after);expect(writes.filter(line=>line.startsWith("[script] {")),row.name).toEqual(row.expected.map(index=>"[script] "+JSON.stringify(row.steps[index]!.progress)+"\n"));expect(writes.filter(line=>!line.startsWith("[script] {")),row.name).toEqual(row.human.map(index=>"[script] "+formatScriptProcessActivityV1(row.steps[index]!.progress as ScriptProgress,{LANG:"en_US.UTF-8"})+"\n"));
  if(!row.oracle)continue;
  const db=new Database(":memory:");try{
   db.exec(String.raw`
CREATE TABLE policy(slot INTEGER PRIMARY KEY,family TEXT,prefix TEXT,mode TEXT,counter INTEGER);
CREATE TABLE limits(document TEXT);
CREATE TABLE request(n INTEGER,kind TEXT,at REAL,progress TEXT);
CREATE TABLE state(owner TEXT,command TEXT,stage TEXT,opened INTEGER,frame_at REAL,clock REAL);
INSERT INTO state VALUES(NULL,NULL,NULL,0,NULL,NULL);
CREATE TABLE family(name TEXT PRIMARY KEY,count INTEGER,elapsed REAL);
CREATE TABLE pending(slot INTEGER PRIMARY KEY,n INTEGER);
CREATE TABLE wire(sequence INTEGER PRIMARY KEY,n INTEGER);
CREATE TABLE decision(slot INTEGER,family TEXT,count INTEGER,elapsed REAL,bad INTEGER,reset INTEGER,first INTEGER,due INTEGER);
CREATE VIEW candidate AS SELECT r.*,json_extract(progress,'$.owner')owner,json_extract(progress,'$.command')command,json_extract(progress,'$.stage')stage,json_extract(progress,'$.activity.resource')resource,json_extract(progress,'$.activity.mode')mode,json_extract(progress,'$.activity.elapsedMs')elapsed FROM request r;
CREATE VIEW classified AS SELECT c.*,p.slot,p.family,CASE WHEN p.counter THEN CAST(substr(resource,length(prefix)+1)AS INTEGER)END count FROM candidate c LEFT JOIN policy p ON c.stage='running' AND c.mode=p.mode AND ((p.counter=0 AND c.resource=p.prefix AND c.elapsed=0)OR(p.counter=1 AND substr(c.resource,1,length(p.prefix))=p.prefix AND length(substr(c.resource,length(p.prefix)+1))>0 AND substr(c.resource,length(p.prefix)+1)NOT GLOB '*[^0-9]*' AND(substr(c.resource,length(p.prefix)+1)='0' OR substr(c.resource,length(p.prefix)+1,1)BETWEEN'1'AND'9')AND CAST(substr(c.resource,length(p.prefix)+1)AS INTEGER)<=json_extract((SELECT document FROM limits),'$.maximumCompleted'))) AND c.elapsed BETWEEN 0 AND json_extract((SELECT document FROM limits),'$.maximumElapsedMilliseconds') AND length(resource)<=json_extract((SELECT document FROM limits),'$.maximumResourceCharacters') AND length(owner)BETWEEN 1 AND json_extract((SELECT document FROM limits),'$.maximumOwnerCharacters') AND length(command)BETWEEN 1 AND json_extract((SELECT document FROM limits),'$.maximumCommandCharacters') AND command NOT GLOB '*[^A-Za-z0-9:_/.-]*' AND (SELECT count(*)FROM json_each(progress))=4 AND (SELECT count(*)FROM json_each(progress,'$.activity'))=3;
CREATE VIEW boundary AS SELECT 1 changed FROM candidate c,state s WHERE c.kind='publish' AND s.owner IS NOT NULL AND(c.owner<>s.owner OR c.command<>s.command OR c.stage<>s.stage);
CREATE TRIGGER consume AFTER INSERT ON request BEGIN
 INSERT INTO wire(n)SELECT n FROM pending WHERE EXISTS(SELECT 1 FROM boundary)ORDER BY n;
 DELETE FROM pending WHERE EXISTS(SELECT 1 FROM boundary);
 UPDATE family SET count=NULL,elapsed=NULL WHERE EXISTS(SELECT 1 FROM boundary);
 UPDATE state SET opened=0,frame_at=NULL,clock=NULL WHERE EXISTS(SELECT 1 FROM boundary);
 UPDATE state SET owner=(SELECT owner FROM candidate),command=(SELECT command FROM candidate),stage=(SELECT stage FROM candidate)WHERE NEW.kind='publish';
 DELETE FROM decision;
 INSERT INTO decision SELECT c.slot,c.family,c.count,c.elapsed,CASE WHEN c.at IS NULL OR s.clock IS NOT NULL AND c.at<s.clock THEN 1 ELSE 0 END,CASE WHEN c.family<>'replay' AND(f.count IS NOT NULL AND c.count<f.count OR f.elapsed IS NOT NULL AND c.elapsed<f.elapsed)THEN 1 ELSE 0 END,1-s.opened,CASE WHEN s.opened=1 AND c.at-s.frame_at>=json_extract((SELECT document FROM limits),'$.minimumPublicationMilliseconds')THEN 1 ELSE 0 END FROM classified c,state s LEFT JOIN family f ON f.name=c.family;
 INSERT INTO wire(n)SELECT p.n FROM pending p,decision d WHERE NEW.kind='flush' OR d.slot IS NULL OR d.bad=1 OR d.reset=1 AND p.slot IN(SELECT slot FROM policy WHERE family=d.family)ORDER BY p.n;
 DELETE FROM pending WHERE NEW.kind='flush' OR EXISTS(SELECT 1 FROM decision d WHERE d.slot IS NULL OR d.bad=1 OR d.reset=1 AND pending.slot IN(SELECT slot FROM policy WHERE family=d.family));
 INSERT INTO wire(n)SELECT NEW.n FROM decision WHERE NEW.kind='publish' AND(slot IS NULL OR bad=1 OR reset=1 OR first=1);
 INSERT OR REPLACE INTO pending SELECT slot,NEW.n FROM decision WHERE NEW.kind='publish' AND slot IS NOT NULL AND bad=0 AND reset=0 AND first=0;
 INSERT INTO wire(n)SELECT p.n FROM pending p,decision d WHERE NEW.kind='publish' AND d.slot IS NOT NULL AND d.bad=0 AND d.reset=0 AND d.first=0 AND d.due=1 ORDER BY p.n;
 DELETE FROM pending WHERE EXISTS(SELECT 1 FROM decision WHERE NEW.kind='publish' AND slot IS NOT NULL AND bad=0 AND reset=0 AND first=0 AND due=1);
 UPDATE state SET opened=CASE WHEN NEW.at IS NULL THEN 0 ELSE 1 END,frame_at=CASE WHEN d.bad=1 OR d.reset=1 OR d.first=1 OR d.due=1 THEN NEW.at ELSE frame_at END,clock=NEW.at FROM decision d WHERE NEW.kind='publish' AND d.slot IS NOT NULL;
 UPDATE family SET count=d.count,elapsed=d.elapsed FROM decision d WHERE NEW.kind='publish' AND d.slot IS NOT NULL AND family.name=d.family;
END;
`);
   db.query("insert into limits values(?1)").run(JSON.stringify(policy));db.query("insert into policy select cast(key as integer),json_extract(value,'$.family'),json_extract(value,'$.resourcePrefix'),json_extract(value,'$.mode'),json_extract(value,'$.counter') from json_each(?1)").run(JSON.stringify(policy.slots));db.query("insert into family select value,null,null from json_each(?1)").run(JSON.stringify(policy.families));const oracleAfter:number[]=[];
   for(const[index,step]of row.steps.entries()){db.exec("delete from request");db.query("insert into request values(?1,?2,?3,?4)").run(index,step.kind,step.kind==="publish"&&Number.isFinite(Number(step.at))?Number(step.at):null,JSON.stringify(step.kind==="publish"?step.progress:{}));oracleAfter.push((db.query("select count(*)n from wire").get()as{n:number}).n);expect((db.query("select count(*)n from pending").get()as{n:number}).n).toBeLessThanOrEqual(policy.maximumPendingRows);}
   expect((db.query("select n from wire order by sequence").all()as{n:number}[]).map(result=>result.n),row.name+" SQLite original indices").toEqual(row.expected);expect(oracleAfter,row.name+" SQLite publication boundary").toEqual(row.after);
  }finally{db.close();}
 }
}

async function scenario18(){
 const dense=fixture.dependencyWorkCases.find(row=>row.name==="dense-eleven-slots-share-one-window")!,steps=dense.steps.filter(step=>step.kind==="publish"&&Number(step.at)<5000),expected=[0,1,2,3,4,5,6,8,9,10,11,12],primaries:[boolean,unknown][]=[[false,undefined],[true,undefined],[true,null],[true,false],[true,0],[true,""],[true,Object.freeze({workPrimary:true})]];
 for(const[failed,primary]of primaries)for(const rejectFlush of[false,true]){
  const nowSpy=spyOn(performance,"now").mockReturnValue(0),writes:string[]=[],sink=Object.freeze({sink:true}),cancel=Object.freeze({cancel:true}),spy=spyOn(process.stderr,"write").mockImplementation(((text:unknown)=>{const value=String(text);writes.push(value);if(rejectFlush&&value.startsWith("[script] {")&&value.includes('"resource":"dependencies:store-ownership:list:128"'))throw sink;return true;})as typeof process.stderr.write);let callbacks=0,yields=0,checks=0,rejected=false,rejection:unknown;
  try{try{const value=await withFixtureRootEnvelopeV1(createScriptProcessEnvelope({version:1,owner:"dependency-original",maximumElapsedMilliseconds:0},{fixture:"dependency-work"},Date.now()),async original=>{const signal=original.control.signal,stop=new AbortController(),phase=createIssuedResourceControlV1(original,"dependency-work",0,stop.signal);for(const step of steps){requireIssuedScriptInvocationV1(original);checks++;await phase.publish(step.progress!.activity! as Parameters<typeof phase.publish>[0]);callbacks++;await phase.yieldContinuation();yields++;expect(original.control.signal).toBe(signal);}stop.abort(cancel);await expect(phase.publish(steps[0]!.progress!.activity! as Parameters<typeof phase.publish>[0])).rejects.toBe(cancel);requireIssuedScriptInvocationV1(original);checks++;expect(signal.aborted).toBe(false);if(failed)throw primary;return"complete";});expect(value).toBe("complete");}catch(error){rejected=true;rejection=error;}}finally{spy.mockRestore();nowSpy.mockRestore();}
  expect(callbacks).toBe(steps.length);expect(yields).toBe(steps.length);expect(checks).toBe(steps.length+1);expect(rejected).toBe(failed||rejectFlush);if(rejected)expect(rejection).toBe(failed?primary:sink);const rows=writes.filter(line=>line.startsWith("[script] {")).map(line=>JSON.parse(line.slice(9)));expect(rows.map(row=>row.activity.resource)).toEqual((rejectFlush?[0,1]:expected).map(index=>steps[index]!.progress!.activity!.resource));expect(rows.every(row=>row.owner==="dependency-original"&&row.command==="dependency-work")).toBe(true);
 }
}


async function scenario19(){
 const ts=await import("typescript"),source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("process.ts",source,ts.ScriptTarget.Latest,true),names=["sourceProviderCounterV1","cacheScanActivityV1","toolingActivityV1","dependencyWorkActivityV1","selectionStageSlotV1","createScriptProcessProgressWriterV1"],definitions=tree.statements.filter((node):node is import("typescript").FunctionDeclaration=>ts.isFunctionDeclaration(node)&&names.includes(node.name?.text??""));expect(definitions).toHaveLength(names.length);
 const make=new Function("progressSchema","formatScriptProcessActivityV1",ts.transpileModule(definitions.map(node=>node.getText(tree)).join("\n")+";return createScriptProcessProgressWriterV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText)(contract,formatScriptProcessActivityV1),{const:_policy,...schema}=contract,db=new Database(":memory:"),policy=contract.const.selectionStages;
 expect(new Ajv({strict:true}).compile({...schema,$ref:"#/definitions/SelectionStageClockCases"})(fixture.selectionStageClockCases)).toBe(true);expect(policy.commands.length).toBe(policy.maximumDistinctStages);expect(policy.maximumPendingRows).toBe(1);expect(policy.heartbeatMilliseconds).toBe(15000);
 try{for(const row of fixture.selectionStageClockCases){
  const value=db.query("WITH RECURSIVE r AS(SELECT CAST(s.key AS INTEGER)n,json_extract(s.value,'$.at')at,json_extract(s.value,'$.progress.command')command,CASE WHEN json_extract(s.value,'$.progress.owner')=?3 AND json_extract(s.value,'$.progress.stage')=?4 AND json_extract(s.value,'$.progress.command') IN(SELECT value FROM json_each(?2)) AND (SELECT count(*) FROM json_each(s.value,'$.progress'))=3 THEN 1 ELSE 0 END valid FROM json_each(?1)s),s(n,baseline,clock,seen,pending,pendingCommand,last,wire)AS(SELECT -1,NULL,NULL,'{}',-1,NULL,NULL,'' UNION ALL SELECT r.n,CASE WHEN NOT r.valid THEN NULL WHEN r.at IS NULL OR s.clock IS NOT NULL AND r.at<s.clock OR s.baseline IS NULL OR json_extract(s.seen,'$.'||char(34)||r.command||char(34)) IS NULL OR r.at-s.baseline>=?5 THEN r.at ELSE s.baseline END,CASE WHEN r.valid THEN r.at ELSE NULL END,CASE WHEN NOT r.valid THEN '{}' WHEN r.at IS NULL OR s.clock IS NOT NULL AND r.at<s.clock THEN json_object(r.command,1) ELSE json_set(s.seen,'$.'||char(34)||r.command||char(34),1) END,CASE WHEN NOT r.valid OR r.at IS NULL OR s.clock IS NOT NULL AND r.at<s.clock OR s.baseline IS NULL OR json_extract(s.seen,'$.'||char(34)||r.command||char(34)) IS NULL OR r.at-s.baseline>=?5 THEN -1 ELSE r.n END,CASE WHEN r.valid THEN r.command ELSE NULL END,CASE WHEN NOT r.valid THEN NULL WHEN r.at IS NULL OR s.clock IS NOT NULL AND r.at<s.clock OR s.baseline IS NULL OR json_extract(s.seen,'$.'||char(34)||r.command||char(34)) IS NULL OR r.at-s.baseline>=?5 THEN r.command ELSE s.last END,CASE WHEN NOT r.valid OR r.at IS NULL OR s.clock IS NOT NULL AND r.at<s.clock THEN s.wire||CASE WHEN s.pending>=0 AND s.pendingCommand IS NOT s.last THEN ','||s.pending ELSE '' END||','||r.n WHEN s.baseline IS NULL OR json_extract(s.seen,'$.'||char(34)||r.command||char(34)) IS NULL OR r.at-s.baseline>=?5 THEN s.wire||','||r.n ELSE s.wire END FROM s JOIN r ON r.n=s.n+1) SELECT wire||CASE WHEN pending>=0 AND pendingCommand IS NOT last THEN ','||pending ELSE '' END wire FROM s ORDER BY n DESC LIMIT 1").get(JSON.stringify(row.steps),JSON.stringify(policy.commands),policy.owner,policy.stage,policy.heartbeatMilliseconds)as{wire:string},oracle=value.wire.split(",").filter(Boolean).map(Number);expect(oracle,row.name).toEqual(row.expected);
  let now=0;const writes:string[]=[],writer=make((line:string)=>writes.push(line),{LANG:"en"},()=>now);for(const step of row.steps){now=step.at===null?Number.NaN:step.at;writer.publish(step.progress as ScriptProgress);}writer.flush();expect(writes.filter(line=>line.startsWith("[script] {")).map(line=>JSON.parse(line.slice(9))),row.name).toEqual(row.expected.map(index=>row.steps[index]!.progress));
 }}finally{db.close();}
}

async function scenario20(){
 const policy=contract.const.selectionStages,events=[0,1,2,0,3,4,1,0].map(slot=>({owner:policy.owner,command:policy.commands[slot]!,stage:"running"as const}));
 for(const rejectFlush of[false,true]){let zeroWrites=0;const now=spyOn(performance,"now").mockReturnValue(0),writes:string[]=[],primary=Object.freeze({selectionStagePrimary:true}),presentation=Object.freeze({selectionStagePresentation:true}),spy=spyOn(process.stderr,"write").mockImplementation(((text:unknown)=>{const value=String(text);writes.push(value);if(value.includes(policy.commands[0]!))zeroWrites++;if(rejectFlush&&zeroWrites===2)throw presentation;return true;})as typeof process.stderr.write);let callbacks=0,yields=0,checks=0;
  try{await expect(withFixtureRootEnvelopeV1(createScriptProcessEnvelope({version:1,owner:policy.owner,maximumElapsedMilliseconds:0},{fixture:"selection-stages"},Date.now()),async original=>{const signal=original.control.signal;for(const event of events){requireIssuedScriptInvocationV1(original);checks++;now.mockReturnValue(callbacks*300);await original.control.publish(event);callbacks++;await original.control.yieldContinuation();yields++;expect(original.control.signal).toBe(signal);}requireIssuedScriptInvocationV1(original);checks++;throw primary;})).rejects.toBe(primary);expect(callbacks).toBe(events.length);expect(yields).toBe(events.length);expect(checks).toBe(events.length+1);expect(writes.length).toBeLessThan(events.length);if(!rejectFlush)expect(writes.filter(line=>line.startsWith("[script] {")).map(line=>JSON.parse(line.slice(9)))).toEqual([0,1,2,4,5,7].map(index=>events[index]));}
  finally{spy.mockRestore();now.mockRestore();}
 }
}


async function scenario21(){
 const policy=contract.const.selectionStages,primary=Object.freeze({selectionStageCancelled:true}),stop=new AbortController(),writes:string[]=[],now=spyOn(performance,"now").mockReturnValue(0),spy=spyOn(process.stderr,"write").mockImplementation(((value:unknown)=>{writes.push(String(value));return true;})as typeof process.stderr.write);let callbacks=0,yields=0;
 try{await expect(withFixtureRootEnvelopeV1(createScriptProcessEnvelope({version:1,owner:policy.owner,maximumElapsedMilliseconds:0},{fixture:"selection-stage-cancel"},Date.now()),original=>withScriptInvocationSignalV1(original,stop.signal,async current=>{
  for(const command of policy.commands.slice(0,2)){requireIssuedScriptInvocationV1(current);await current.control.publish({owner:policy.owner,command,stage:"running"});callbacks++;await current.control.yieldContinuation();yields++;}
  stop.abort(primary);await expect(Promise.resolve().then(()=>{requireIssuedScriptInvocationV1(current);return current.control.publish({owner:policy.owner,command:policy.commands[2]!,stage:"running"});})).rejects.toBe(primary);await expect(Promise.resolve().then(()=>{requireIssuedScriptInvocationV1(current);return current.control.yieldContinuation();})).rejects.toBe(primary);throw primary;
 }))).rejects.toBe(primary);expect(callbacks).toBe(2);expect(yields).toBe(2);expect(writes.filter(line=>line.startsWith("[script] {")).map(line=>JSON.parse(line.slice(9)).command)).toEqual(policy.commands.slice(0,2));}
 finally{spy.mockRestore();now.mockRestore();}
}

async function scenario22(){
  const database = new Database(":memory:"), { scriptProcessMachineRowsV1 } = await import("../../🟦️.ts");
  try {
    const cases: [Record<string, string>, boolean, number][] = [[{}, true, 0], [{}, false, 1], [{ SEMIO_SCRIPT_PROGRESS: "machine" }, true, 1], [{ SEMIO_SCRIPT_PROGRESS: "human" }, false, 0], [{ SEMIO_SCRIPT_PROGRESS: "other" }, true, 0], [{ SEMIO_SCRIPT_PROGRESS: "other" }, false, 1]];
    for (const [environment, terminal, expected] of cases) {
      const oracle = database.query("select case ?1 when 'machine' then 1 when 'human' then 0 else 1-?2 end rows").get(environment.SEMIO_SCRIPT_PROGRESS ?? null, terminal ? 1 : 0) as { rows: number };
      expect(oracle.rows).toBe(expected);
      expect(scriptProcessMachineRowsV1(environment, terminal), JSON.stringify([environment, terminal])).toBe(expected === 1);
    }
    const row = fixture.cases.find(candidate => candidate.expected !== null)!, progress = row.progress as ScriptProgress;
    const saved = process.env.SEMIO_SCRIPT_PROGRESS, names = languageVariables, languages = Object.fromEntries(names.map(name => [name, process.env[name]]));
    for (const name of names) delete process.env[name];
    process.env.LANG = "en";
    try {
      for (const [choice, machine] of [["human", false], ["machine", true]] as const) {
        process.env.SEMIO_SCRIPT_PROGRESS = choice;
        const writes: string[] = [], spy = spyOn(process.stderr, "write").mockImplementation(((text: unknown) => { writes.push(String(text)); return true; }) as typeof process.stderr.write);
        try {
          await withFixtureRootEnvelopeV1(createScriptProcessEnvelope({ version: 1, owner: "process-progress-fixture", maximumElapsedMilliseconds: 0 }, {}, Date.now()), async invocation => { await invocation.control.publish(progress); await invocation.control.yieldContinuation(); });
        } finally { spy.mockRestore(); }
        expect(writes, choice).toEqual([...(machine ? [`[script] ${JSON.stringify(progress)}\n`] : []), `[script] ${row.expected}\n`]);
      }
    } finally {
      if (saved === undefined) delete process.env.SEMIO_SCRIPT_PROGRESS; else process.env.SEMIO_SCRIPT_PROGRESS = saved;
      for (const [name, value] of Object.entries(languages)) if (value === undefined) delete process.env[name]; else process.env[name] = value;
    }
  } finally { database.close(); }
}

async function scenario23(){
  const database = new Database(":memory:"), phases = contract.const.stagePhases, selection = contract.const.selectionStages;
  try {
    expect(Object.keys(phases.labels.en.phases)).toEqual(Object.keys(phases.labels.de.phases));
    for (const command of Object.keys(phases.labels.en.phases)) expect(selection.commands, command).not.toContain(command);
    for (const [language, labels] of Object.entries(phases.labels) as [string, { template: string; phases: Record<string, string> }][]) for (const command of Object.keys(labels.phases)) {
      const oracle = database.query("select replace(replace(json_extract(?1,'$.template'),'{command}',?2),'{phase}',json_extract(?1,'$.phases.\"'||?2||'\"')) text").get(JSON.stringify(labels), command) as { text: string };
      expect(formatScriptProcessActivityV1({ owner: phases.owner, command, stage: "running" } as ScriptProgress, { SEMIO_LANGUAGE: language }), `${language} ${command}`).toBe(oracle.text);
      expect(labels.phases[command]).not.toMatch(/\{|\}/u);
    }
    const first = Object.keys(phases.labels.en.phases)[0]!;
    for (const progress of [{ owner: "other", command: first, stage: "running" }, { owner: phases.owner, command: first, stage: "complete" }, { owner: phases.owner, command: "build:unlisted", stage: "running" }, { owner: phases.owner, command: first, stage: "running", extra: 1 }]) expect(formatScriptProcessActivityV1(progress as unknown as ScriptProgress, { LANG: "en" })).toBeNull();
    expect(formatScriptProcessActivityV1({ owner: phases.owner, command: first, stage: "running" } as ScriptProgress, { LANG: "de" })).toContain("Quellen");
    const ts = await import("typescript"), source = readFileSync(new URL("../../🟦️.ts", import.meta.url), "utf8"), tree = ts.createSourceFile("process.ts", source, ts.ScriptTarget.Latest, true), names = ["sourceProviderCounterV1", "cacheScanActivityV1", "toolingActivityV1", "dependencyWorkActivityV1", "selectionStageSlotV1", "createScriptProcessProgressWriterV1"], definitions = tree.statements.filter((node): node is import("typescript").FunctionDeclaration => ts.isFunctionDeclaration(node) && names.includes(node.name?.text ?? ""));
    expect(definitions).toHaveLength(names.length);
    const make = new Function("progressSchema", "formatScriptProcessActivityV1", ts.transpileModule(definitions.map(node => node.getText(tree)).join("\n") + ";return createScriptProcessProgressWriterV1;", { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText)(contract, formatScriptProcessActivityV1);
    const second = Object.keys(phases.labels.en.phases)[1]!, steps: [number, string][] = [[0, first], [1000, first], [1000, second], [14999, first], [15000, first], [30000, first], [30001, second], [45000, second]];
    let now = 0;
    const writes: string[] = [], writer = make((line: string) => writes.push(line), { LANG: "en" }, () => now, true);
    for (const [at, command] of steps) { now = at; writer.publish({ owner: phases.owner, command, stage: "running" } as ScriptProgress); }
    writer.flush();
    expect(writes.filter(line => line.startsWith("[script] {"))).toHaveLength(steps.length);
    const dueAt = database.query("with recursive r(n,at,c) as (select 0,0,'' ) select 1").get();
    expect(dueAt).toBeTruthy();
    const sentences = writes.filter(line => !line.startsWith("[script] {")), expected = (() => { const last = new Map<string, number>(), out: string[] = []; for (const [at, command] of steps) { const previous = last.get(command); if (previous === undefined || at < previous || at - previous >= phases.heartbeatMilliseconds) { last.set(command, at); out.push(`[script] ${phases.labels.en.template.replace("{command}", command).replace("{phase}", phases.labels.en.phases[command as keyof typeof phases.labels.en.phases])}\n`); } } return out; })();
    expect(sentences).toEqual(expected);
    expect(sentences).toHaveLength(5);
  } finally { database.close(); }
}

async function scenario24(){
 const row=fixture.sourceCases.find(candidate=>candidate.expected!==null)!,progress:ScriptProgress={owner:"process-progress-fixture",command:"compiler",stage:"running",activity:{resource:row.resource,mode:"shared",elapsedMs:0}};
 const en=formatScriptProcessActivityV1(progress,{SEMIO_LANGUAGE:"en"}),de=formatScriptProcessActivityV1(progress,{SEMIO_LANGUAGE:"de"});
 expect(noticeLanguagesV1(["en","de"] as const,{LANG:"C"})).toEqual(["en","de"]);expect(en).not.toBe(de);
 for(const environment of [{},{LANG:"C"},{LC_ALL:"fr_FR.UTF-8",LANG:"de_DE.UTF-8"},{SEMIO_LANGUAGE:"fr"}])expect(formatScriptProcessActivityV1(progress,environment),JSON.stringify(environment)).toBe(`${en}\n${de}`);
}

async function scenario25(){
 const{const:_policy,...schema}=contract;
 const validate=new Ajv({strict:true}).compile({...schema,$ref:"#/definitions/ParserCases"});
 expect(validate(fixture.toolingCountCases)).toBe(true);
 for(const row of fixture.toolingCountCases){
  const frame:ScriptProgress={owner:"tooling-count",command:row.command,stage:"running",activity:{resource:row.resource,mode:"shared",elapsedMs:row.elapsedMs}};
  expect(formatScriptProcessActivityV1(frame,row.environment),row.resource).toBe(row.expected);
 }
}

async function sourceAdmissionCadence(){
 const ts=await import("typescript"),source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("process.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find((item):item is import("typescript").FunctionDeclaration=>ts.isFunctionDeclaration(item)&&item.name?.text==="createScriptProcessProgressWriterV1");
 expect(node).toBeDefined();
 const script=ts.transpileModule(node!.getText(tree)+";return createScriptProcessProgressWriterV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const make=new Function("progressSchema","formatScriptProcessActivityV1","selectionStageSlotV1","dependencyWorkActivityV1","sourceProviderCounterV1","cacheScanActivityV1","toolingActivityV1",script)(contract,()=>"source",()=>null,()=>null,()=>null,()=>false,()=>null);
 const {const:_policy,...schema}=contract,validate=new Ajv({strict:true}).compile({...schema,$ref:"#/definitions/SourceCadenceFixture"});
 expect(validate(sourceCadence)).toBe(true);
 const db=new Database(":memory:"),due=db.query("select case when ?1=1 or ?2=1 or ?3 is null or ?4-?3>=?5 then 1 else 0 end as emit"),oracle:number[]=[],writes:string[]=[];
 let now=0,last:number|null=null;
 try{
  const writer=make((line:string)=>writes.push(line),{LANG:"en"},()=>now);
  for(const step of sourceCadence.steps){
   now=step.at;const end=step.phase==="complete",start=step.phase==="cfg"&&step.unit===1;
   if((due.get(Number(start),Number(end),last,now,contract.const.sourceAdmission.minimumPublicationMilliseconds) as {emit:number}).emit){oracle.push(step.unit);last=now;}
   writer.publish({owner:"fixture",command:"compiler",stage:"running",activity:{resource:contract.const.sourceAdmission.resourcePrefix+JSON.stringify({version:1,phase:step.phase,unit:step.unit,units:4,packageName:"pkg",readOperations:0,files:0,bytes:0}),mode:"shared",elapsedMs:now}});
  }
  writer.flush();
  const actual=writes.filter(line=>line.startsWith("[script] {")).map(line=>JSON.parse(JSON.parse(line.slice(9)).activity.resource.slice(contract.const.sourceAdmission.resourcePrefix.length)).unit);
  expect(oracle).toEqual(sourceCadence.expected);expect(actual).toEqual(oracle);
 }finally{db.close();}
}

const scenarios=[
 ["process-progress-uses-neutral-long-activity-words-and-preserves",scenario0],
 ["provider-presentation-follows-neutral-monotonic-clock-rows-and-independent",scenario1],
 ["provider-actual-original-publisher-preserves-every-checkpoint-and-flushes",scenario2],
 ["provider-counters-use-bounded-localized-actual-writer-messages",scenario3],
 ["source-admission-work-has-localized-bounded-counters-and-keeps",scenario4],
 ["source-admission-cadence-preserves-checkpoints",sourceAdmissionCadence],
 ["parser-source-work-has-localized-bounded-operation-counters-at",scenario5],
 ["queue-wait-names-the-holder-s-state-phase-counters",scenario6],
 ["queue-wait-names-the-head-request-and-position-in",scenario7],
 ["cache-scan-presentation-follows-neutral-monotonic-rows-and-independent",scenario8],
 ["cache-scan-formatter-uses-bounded-localized-typed-paths-and",scenario9],
 ["cache-scan-actual-original-retains-all-checkpoints-and-primary",scenario10],
 ["cache-deletion-presentation-keeps-unit-elapsed-resets-inside-one",scenario11],
 ["cache-deletion-formatter-names-actual-work-without-inventing-aggregate",scenario12],
 ["cache-deletion-actual-original-preserves-every-checkpoint-across-unit",scenario13],
 ["build-tool-presentation-follows-neutral-unit-clocks-and-independent",scenario14],
 ["build-tool-formatter-uses-closed-localized-activities-and-independent",scenario15],
 ["build-tool-actual-original-preserves-every-checkpoint-cancellation-and",scenario16],
 ["dependency-work-presentation-follows-bounded-interleaved-frames-and-independent",scenario17],
 ["dependency-work-actual-original-preserves-checkpoints-cancellation-and-exact",scenario18],
 ["selection-stage-presentation-follows-closed-neutral-clocks-and-independent",scenario19],
 ["selection-stage-actual-original-retains-every-checkpoint-and-primary",scenario20],
 ["selection-stage-pending-presentation-cannot-postpone-actual-original-cancellation",scenario21],
 ["the-machine-rows-go-to-pipes-and-machine-readers",scenario22],
 ["phase-frames-get-a-throttled-sentence-in-both-languages",scenario23],
 ["a-progress-line-without-a-chosen-language-is-written",scenario24],
 ["sdk-work-progress-renders-only-bounded-counts-in-both",scenario25],
] as const;

export default defineTestAdapter({implementation:"typescript",scenarios:Object.fromEntries(scenarios.map(([id,run])=>[id,{subject:async()=>{await run();return{projection:{id,verdict:"agree"}};}}]))});
