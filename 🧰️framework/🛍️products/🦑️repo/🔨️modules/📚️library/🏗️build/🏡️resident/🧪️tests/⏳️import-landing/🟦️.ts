/** ⏳ Contract: a worker that ends because a file a peer just wrote imports a file that has not landed yet waits for that file (observed by its path, announced in English and German with the importer) and continues the moment it appears, instead of restarting three times in no time and giving up; it refuses only when the replica has settled and the import is still missing, naming the importer and, when known, its last author.
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🔕️quiet/🟨️.mjs */
import{afterEach,expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{createSlicePoolV1}from"../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs";
import{missingImportOfV1}from"../../🏗️composition/🌐️host/👷️slice-pool/🔕️quiet/🟨️.mjs";
import{HOST_POLICY_V1,renderBothV1,renderTextV1}from"../../📨️protocol/🎚️policy/🟨️.mjs";
import corpus from"./🔣️.json" with {type:"json"};

const elasticity=HOST_POLICY_V1.sliceHostElasticity as {maximumMegabytes:number;hostCapBasisPoints:number;minimumMegabytes:number};
const directories:string[]=[];
afterEach(()=>{for(const directory of directories.splice(0))rmSync(directory,{recursive:true,force:true});});

const harness=(root:string,tails:readonly(string|"done")[],author:string|null)=>{
 let index=0;const started:number[]=[],progress:any[]=[];
 const pool=createSlicePoolV1({workerUrl:new URL("file:///unused.mjs"),maximum:1,graceMilliseconds:50,heartbeatMilliseconds:corpus.tickMilliseconds/3,
  restartPolicy:{backoffMilliseconds:[1],settleMilliseconds:60000,progressMilliseconds:60,totalMaximum:100,sameCauseMaximum:3},
  quietPolicy:{milliseconds:corpus.quietMilliseconds,maximumMilliseconds:60000,totalMaximumMilliseconds:60000,floorMilliseconds:1},
  lastChange:()=>({at:"2026-12-03T10:00:00.000Z",...author===null?{}:{author}}),
  hostMegabytes:16384,elasticity,unlearnedMegabytes:2048,
  reserve:async({megabytes}:{megabytes:number})=>({megabytes,attach:()=>undefined,release:()=>undefined}),
  createWorker:()=>{const step=tails[Math.min(index++,tails.length-1)]!,listeners:Record<string,(value:unknown)=>void>={};started.push(index);queueMicrotask(()=>step==="done"?listeners.message?.({type:"done",graph:{}}):listeners.exit?.(75));return{pid:undefined,stderrTail:()=>step==="done"?"":step,on:(event:string,listener:(value:unknown)=>void)=>{listeners[event]=listener;},terminate:async()=>0};}});
 return{pool,started,progress,run:()=>pool.run({root},{onProgress:(_ms:number,detail:any)=>progress.push(detail)})};
};

test("the parser reads exactly the import a cause names, with or without the unsettled prefix, and nothing else",()=>{
 for(const row of corpus.causes)expect(missingImportOfV1(row.text),row.text).toEqual(row.parsed===null?undefined:row.parsed);
});

for(const scenario of corpus.scenarios)test(scenario.name,async()=>{
 const root=mkdtempSync(join(tmpdir(),"import-landing-"));directories.push(root);
 const directory=join(root,"installer"),importer=join(directory,"🟦️.ts"),target=join(directory,"🧬️schema","🔣️.json");
 mkdirSync(directory,{recursive:true});writeFileSync(importer,'import "./🧬️schema/🔣️.json";\n');
 const cause="Private Nx engine import missing: ./🧬️schema/🔣️.json from "+importer;
 const{run,progress,started,pool}=harness(root,[cause,"done"],scenario.author);
 const lands=scenario.landsAfterTicks===null?undefined:setTimeout(()=>{mkdirSync(join(directory,"🧬️schema"));writeFileSync(target,"{}");},scenario.landsAfterTicks*corpus.tickMilliseconds);
 const began=Date.now(),outcome=await run().then(()=>({done:true}) as any,reason=>({error:reason}) as any);
 clearTimeout(lands);await pool.close();
 const waits=progress.map(detail=>detail?.decision).filter(decision=>decision?.key==="import-waiting");
 expect(started.length).toBe(scenario.starts);
 if(scenario.outcome==="converged"){
  expect(outcome.done).toBe(true);
  expect(Date.now()-began,"it waited for the file, not for the quiet window").toBeLessThan(corpus.quietMilliseconds*3);
  expect(waits.length).toBeGreaterThan(0);
  for(const language of["en","de"] as const){
   const text=renderTextV1("host-slice-owners-import-waiting",{seconds:1,phase:"reservation",done:0,total:0,owners:"",used:0,budget:900,kind:waits[0].kind,limit:60,cause:waits[0].cause},[language])![language];
   expect(text).toContain("🟦️.ts");expect(text).toContain("🔣️.json");expect(text).not.toMatch(/\{[a-z]+\}/u);
  }
 }else{
  expect(outcome.error?.code).toBe("slice-import-missing");expect(outcome.error.key).toBe(scenario.key);
  expect(Date.now()-began,"it waited for the replica to settle before refusing").toBeGreaterThanOrEqual(corpus.quietMilliseconds*0.8);
  for(const language of["en","de"] as const){
   const text=renderBothV1(outcome.error.key,outcome.error.fields)[language];
   expect(text).toContain("🟦️.ts");expect(text).toContain("🔣️.json");expect(text).toContain("2026-12-03T10:00:00.000Z");expect(text).not.toMatch(/\{[a-z]+\}/u);
   if(scenario.author!==null)expect(text).toContain(scenario.author);
  }
 }
},30_000);
