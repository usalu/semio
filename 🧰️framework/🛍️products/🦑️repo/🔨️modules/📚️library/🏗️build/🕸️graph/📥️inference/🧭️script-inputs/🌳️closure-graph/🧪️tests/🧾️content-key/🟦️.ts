/** 🧾️ Contract: a `closure-graph` row holds or fails on the bytes of the files its closure reached, whatever graph the judging process has: the writer leaves a side record per closure digest (every reached file of the workspace with the sha-256 of its bytes), and a fresh process whose machine graph never reached the disk (a writer killed inside the save delay) judges `hit` after an edit of a file outside the closure and `stale` after an edit of a file inside it. The record lies packed on the disk, a damaged one holds nothing, and it is compared with an independent walk of the tree.
 * @see ../../🟨️.mjs */
import{expect,setDefaultTimeout,test}from"bun:test";
import{mkdtempSync,readdirSync,readFileSync,realpathSync,rmSync,statSync,unlinkSync,utimesSync,writeFileSync}from"node:fs";
import{spawnSync}from"node:child_process";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{brotliDecompressSync}from"node:zlib";
import{CLOSURE_CONTENT_RETENTION_V1,pruneClosureContentV1}from"../../../🧹️retention/🟨️.mjs";

setDefaultTimeout(180000);
const scripts=fileURLToPath(new URL("../../../🟨️.mjs",import.meta.url)),inference=fileURLToPath(new URL("../../../../🟨️.mjs",import.meta.url));
const observation=fileURLToPath(new URL("../../../../../../👁️observation/🟨️.mjs",import.meta.url));
const child=`
const inference=await import(${JSON.stringify(inference)});await inference.libraryBootstrap;
const scripts=await import(${JSON.stringify(scripts)});
const observation=await import(${JSON.stringify(observation)});
const root=process.env.ROOT;
if(process.env.MODE==="write"){
 const cache=Object.assign(scripts.createScriptInputCache({workspaceRoot:root}),{generatedOutput:()=>undefined});
 (await import("node:fs")).mkdirSync((await import("node:path")).dirname(scripts.closureContentDirectoryV1(root)),{recursive:true});
 const question={roots:[root+"/a.ts"],requiredSources:true},captured=await observation.captureObservedSourceInputsV1(()=>scripts.closureGraphAnswerV1(cache,root,question,{}),undefined,false),fact=captured.value;
 console.log(JSON.stringify({fact,segments:scripts.closureGraphSegmentsV1(cache,root,question),directory:scripts.closureContentDirectoryV1(root),cacheObservations:captured.observations.filter(row=>row.path.includes("closure-content")),sourceObservations:captured.observations.length}));
}else{
 const given=JSON.parse(process.env.GIVEN);
 console.log(JSON.stringify({holds:scripts.closureGraphFactHoldsV1(root,given.segments,given.fact)}));
}
process.exit(0);
`;
const run=(env:Record<string,string>)=>{
 const ran=spawnSync(process.execPath,["-e",child],{encoding:"utf8",env:{...process.env,...env}});
 expect(ran.status,ran.stderr).toBe(0);return JSON.parse(ran.stdout.trim().split("\n").at(-1)!);
};

test("a fresh process judges a row by the bytes of its closure when no stored graph reached the disk",()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"content-key-"))),stores=realpathSync(mkdtempSync(join(tmpdir(),"content-key-store-")));
 try{
  writeFileSync(join(root,"a.ts"),'import "./b"; export const a=1;\n');writeFileSync(join(root,"b.ts"),'import "./c"; export const b=2;\n');writeFileSync(join(root,"c.ts"),"export const c=3;\n");writeFileSync(join(root,"unrelated.ts"),"export const u=1;\n");
  const env={ROOT:root,SEMIO_MACHINE_STATE_DIRECTORY:stores},written=run({...env,MODE:"write"});
  expect(written.sourceObservations).toBeGreaterThan(0);expect(written.cacheObservations).toEqual([]);
  const stored=readdirSync(written.directory).filter(name=>name.includes(".json"));expect(stored.length).toBe(1);expect(stored[0]).toEndWith(".json.br");
  const place=join(written.directory,stored[0]!),packed=readFileSync(place),record=JSON.parse(brotliDecompressSync(packed).toString("utf8"));
  const oracle=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify({root,entry:"a.ts"}),encoding:"utf8"});
  expect(oracle.status,oracle.stderr).toBe(0);
  const expected=JSON.parse(oracle.stdout);
  expect(record.files).toEqual(expected.files);
  expect(record.lookups).toEqual(expected.lookups);
  const judge=()=>run({...env,MODE:"judge",GIVEN:JSON.stringify({fact:written.fact,segments:written.segments})}).holds as boolean;
  expect(judge()).toBe(true);
  writeFileSync(join(root,"unrelated.ts"),"export const u=2;\n");
  expect(judge()).toBe(true);
  writeFileSync(join(root,"c.js"),"export const c=9;\n");
  expect(judge()).toBe(false);
  unlinkSync(join(root,"c.js"));
  expect(judge()).toBe(true);
  writeFileSync(place,packed.subarray(0,packed.length>>1));
  expect(judge(),"half a record vouches for nothing").toBe(false);
  writeFileSync(place,packed);
  expect(judge()).toBe(true);
  const now=Date.now(),plain="0".repeat(64)+".json",hours=(count:number)=>new Date(now-count*3600000),limits={...CLOSURE_CONTENT_RETENTION_V1,maximumBytes:packed.length+100};
  writeFileSync(join(written.directory,plain),"x".repeat(100000));utimesSync(join(written.directory,plain),hours(20),hours(20));utimesSync(place,hours(30),hours(30));
  expect(judge()).toBe(true);expect(statSync(place).mtimeMs,"a record in use is marked as fresh").toBeGreaterThan(now-60000);
  pruneClosureContentV1(written.directory,Date.now()+limits.intervalMilliseconds,limits);
  expect(readdirSync(written.directory).filter(name=>name.includes(".json")),"the plain old record goes, the one in use stays").toEqual([stored[0]!]);
  writeFileSync(join(root,"c.ts"),"export const c=4;\n");
  expect(judge()).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});rmSync(stores,{recursive:true,force:true});}
});

test("the records of a machine may take half a gibibyte",()=>{
 expect(CLOSURE_CONTENT_RETENTION_V1.maximumBytes).toBe(512*1024**2);
});
