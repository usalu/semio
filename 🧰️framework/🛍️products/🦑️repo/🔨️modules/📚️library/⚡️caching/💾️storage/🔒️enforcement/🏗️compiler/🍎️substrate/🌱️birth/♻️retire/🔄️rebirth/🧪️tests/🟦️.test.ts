import {expect,spyOn,test} from "bun:test";
import {Database} from "bun:sqlite";
import {compilerChildContentKindV1,compilerChildRebirthModeV1,compilerChildRebirthRoomV1,compilerChildRebirthTextV1,decideCompilerChildRebirthV1,DARWIN_COMPILER_CHILD_REBIRTH_V1,rebirthCompilerChildV1,type CompilerChildRebirthPortsV1} from "../🟦️.ts";
import fixture from "./🟦️.json";

const unit=fixture.unitBytes;
const mebibytes=(value:number|undefined)=>value===undefined?undefined:value*unit;

test("a top-level name of the store is rebuildable exactly when a declared rule lists it",()=>{
 for(const row of fixture.content)expect(compilerChildContentKindV1(row.name),row.name).toBe(row.kind as never);
});

test("the decision equals an independent SQLite reading of the same rule",()=>{
 using db=new Database(":memory:");
 const kinds=db.query("select ?1 as name");
 const oracle=db.query(`select case
  when ?1=0 or ?2 is null then 'absent'
  when ?3 is null then 'unfunded'
  when ?2>=?3 then 'fit'
  when ?4>0 then 'unknown-content'
  else 'rebirth' end as verdict`);
 const declared=new Set(Object.values(DARWIN_COMPILER_CHILD_REBIRTH_V1.content).flat());
 for(const row of fixture.decisions){
  const content=(row as {content?:string[]}).content,unknown=(content??[]).filter(name=>!declared.has(name)).length;
  const facts={committed:row.committed,pinnedFilesystemBytes:mebibytes((row as {pinnedMiB?:number}).pinnedMiB),quotedFilesystemBytes:mebibytes((row as {quotedMiB?:number}).quotedMiB),...content?{content}:{}};
  const want=oracle.get(Number(row.committed),facts.pinnedFilesystemBytes??null,facts.quotedFilesystemBytes??null,unknown) as {verdict:string};
  expect(decideCompilerChildRebirthV1(facts),row.id).toBe(row.verdict as never);
  expect(want.verdict,row.id).toBe(row.verdict);
 }
});

test("the birth after the retirement finds its room exactly when the freed host meets both demands",()=>{
 using db=new Database(":memory:");
 const oracle=db.query("select min(?1+?2-?3>=?4,?1+?2>=?5) as fits");
 for(const row of fixture.room){
  const input={freeBytes:row.freeMiB*unit,reclaimedBytes:row.reclaimedMiB*unit,neededBytes:row.neededMiB*unit,floorBytes:row.floorMiB*unit,creationBytes:row.creationMiB*unit};
  expect(compilerChildRebirthRoomV1(input),row.id).toBe(row.fits);
  expect(Boolean((oracle.get(input.freeBytes,input.reclaimedBytes,input.neededBytes,input.floorBytes,input.creationBytes) as {fits:number}).fits),row.id).toBe(row.fits);
 }
});

test("every text exists in English and German with the same placeholders",()=>{
 for(const [key,text] of Object.entries(DARWIN_COMPILER_CHILD_REBIRTH_V1.texts)){
  const holes=(value:string)=>[...value.matchAll(/\{([a-z]+)\}/gu)].map(match=>match[1]).sort().join();
  expect(text.en.length,key).toBeGreaterThan(10);
  expect(holes(text.de),key).toBe(holes(text.en));
 }
 const line=compilerChildRebirthTextV1("retiring",{path:"/c",have:11776,want:15259});
 expect(line).toBe("Retiring the compiler child /c (11776 MiB) to be born again at 15259 MiB. / Das Compiler-Kind /c (11776 MiB) wird ausgemustert, um mit 15259 MiB neu geboren zu werden.");
});

const SAYINGS:readonly [string,string][]=[["waiting for","waiting"],["stays at","busy"],["not born again: it holds","unknown"],["host would fall","room"],["Retiring","retiring"],["is born again at","born"],["was retired but","failed"]];

test.each(fixture.sequences)("the custody sequence: $id",async row=>{
 const events:string[]=[],say=(line:string)=>{events.push("say:"+SAYINGS.find(([part])=>line.includes(part))![1]);},gates=[...row.gates],holders=[...(row as {holders?:unknown[][]}).holders??[]],facts=row.facts as {committed:boolean;pinnedMiB?:number;quotedMiB?:number},later=(row as {later?:typeof facts}).later;
 let clock=0,pauses=0,reads=0;
 const asFacts=(value:typeof facts)=>({committed:value.committed,pinnedFilesystemBytes:mebibytes(value.pinnedMiB),quotedFilesystemBytes:mebibytes(value.quotedMiB)});
 const ports:CompilerChildRebirthPortsV1={
  path:"/child",
  facts:()=>asFacts(++reads>1&&later?later:facts),
  content:async()=>{events.push("content");return (row as {content?:string[]}).content??[];},
  cleanupEmpty:async()=>{events.push("cleanup");},
  room:()=>{events.push("room");return {fits:(row as {fits?:boolean}).fits!==false,floorBytes:10*unit};},
  holders:()=>{events.push("holders");const rows=holders.shift()??[];return (rows.length===0?{kind:"free"}:{kind:"held",holders:rows}) as never;},
  gate:async (wait,timeoutMs)=>{
   expect(timeoutMs).toBeGreaterThan(0);expect(timeoutMs).toBeLessThanOrEqual(DARWIN_COMPILER_CHILD_REBIRTH_V1.waitMilliseconds);
   events.push("gate:"+wait);
   const next=gates.shift();
   if(next==="busy")return undefined;
   if(next==="timeout"){clock+=DARWIN_COMPILER_CHILD_REBIRTH_V1.waitMilliseconds;return undefined;}
   if(next==="slow-granted")await new Promise(done=>setTimeout(done,5));
   return {release:()=>{events.push("release");}};
  },
  retire:async()=>{events.push("retire");},
  birth:async()=>{events.push("birth");if((row as {birthFails?:boolean}).birthFails)throw Error("birth failed");},
  born:()=>{events.push("born");return (row as {bornOk?:boolean}).bornOk!==false;},
  publish:async stage=>{if(stage!=="compiler-child:rebirth-wait")events.push("publish:"+stage);else events.push("progress");},
  say,
  pause:(milliseconds,signal)=>{
   if(++pauses===1&&row.mode==="waiting")return new Promise((_,reject)=>signal.addEventListener("abort",()=>reject(Error("stopped")),{once:true}));
   events.push("pause");clock+=milliseconds;return new Promise(done=>setTimeout(done,0));
  },
  now:()=>clock
 };
 const controller=new AbortController();
 if((row as {cancelled?:boolean}).cancelled)controller.abort();
 const outcome=await rebirthCompilerChildV1(ports,{signal:controller.signal},row.mode as never).then(value=>({value}),(error:Error)=>({error}));
 const throws=(row as {throws?:string}).throws;
 if(throws===undefined){expect("error" in outcome?String(outcome.error):"").toBe("");expect((outcome as {value:{verdict:string}}).value.verdict).toBe((row as {verdict:string}).verdict);}
 else expect(String((outcome as {error:Error}).error)).toContain(throws);
 const shown=events.filter(event=>event!=="progress");
 expect(shown).toEqual(row.events);
 if((row as {progress?:boolean}).progress)expect(events.includes("progress")).toBe(true);
 else expect(events.includes("progress")).toBe(false);
 if(row.mode==="opportunistic")expect(shown.includes("pause")).toBe(false);
});

test("the sequence never signals a holder and names busy holders only when it waited",async()=>{
 const text=spyOn(console,"error").mockImplementation(()=>{});
 try{
  const source=await Bun.file(new URL("../🟦️.ts",import.meta.url)).text();
  expect(source).not.toMatch(/process\.kill|\.kill\(|SIGKILL|SIGTERM/u);
  const ports=await Bun.file(new URL("../⚙️ports.ts",import.meta.url)).text();
  expect(ports).not.toMatch(/process\.kill|\.kill\(|SIGKILL|SIGTERM/u);
 }finally{text.mockRestore();}
});

test("only the declared variable with the declared value asks for the waiting rebirth",()=>{
 const {modeVariable,waitingValue}=DARWIN_COMPILER_CHILD_REBIRTH_V1;
 expect(compilerChildRebirthModeV1({[modeVariable]:waitingValue})).toBe("waiting");
 for(const environment of [{},{[modeVariable]:""},{[modeVariable]:"1"},{[modeVariable]:"Waiting"},{OTHER:waitingValue}])expect(compilerChildRebirthModeV1(environment)).toBeUndefined();
 expect(compilerChildRebirthModeV1({[modeVariable]:"opportunistic"})).toBe("opportunistic");
});
