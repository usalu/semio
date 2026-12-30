import {test,expect} from "bun:test";
import ts from "typescript";
import {readFileSync} from "node:fs";
import {join} from "node:path";

const root=process.cwd(), native="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build", plugin="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin", fleet="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/☁️stage-fleet";
const paths=[native+"/🧩️component-pass/🟦️.ts",native+"/🧩️component-pass/🧮️stage-memory/🟦️.ts",native+"/🗃️stage-cache/🟦️.ts",plugin+"/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts",fleet+"/🟦️.ts"];
const sources=paths.map(path=>readFileSync(join(root,path),"utf8"));
test("optimizer reservation and cache handoff wiring parses and retains the expected custody",()=>{
 for(let i=0;i<paths.length;i++){const result=ts.transpileModule(sources[i],{fileName:paths[i],reportDiagnostics:true,compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext}});expect((result.diagnostics??[]).filter(row=>row.category===ts.DiagnosticCategory.Error),paths[i]).toEqual([]);}
 const [driver,ledger,cache,commands,shared]=sources;
 expect(driver).toContain("acquireOptimizerMemoryV1(bytes,stageSignal");
 expect(driver).toContain("extraMegabytes:megabytes,signal:growSignal");
 expect(driver).toContain("onGrowthRevoked");
 expect(ledger).toContain("const megabytes=Math.ceil(bytes/MEBI),held=await acquire(megabytes,signal)");
 expect(ledger).toContain("retainCompilerGrowthV1(held,onRevoked)");
 expect(ledger).toContain("release=await options.reserve(request,predictedBytes,signal)");
 expect(ledger).toContain("try{release?.();}finally{running.delete(entry);schedule();}");
 expect(commands).toMatch(/async \(directory, releaseClaim\) => \{ await releaseClaim\(\); await heldStageV1\(work, "optimize"/u);
 expect(cache).toContain("await produce(temporary, async () => undefined)");
 expect(shared).toContain("await produce(directory,releaseClaim)");
 expect(shared).toContain("if(!released&&client.settings.upload)");
});

 test("language-neutral capacity vectors agree with SQLite and production custody",async()=>{
 const {default:Ajv}=await import("ajv/dist/2020.js");
 const {Database}=await import("bun:sqlite");
 const vectors=JSON.parse(readFileSync(new URL("./optimizer-capacity-vectors.json",import.meta.url),"utf8"));
 const schema=JSON.parse(readFileSync(new URL("./optimizer-capacity.schema.json",import.meta.url),"utf8"));
 expect(new Ajv({strict:false}).validate(schema,vectors)).toBe(true);
 const {acquireOptimizerMemoryV1}=await import(join(root,native,"🧩️component-pass/🧮️stage-memory/🟦️.ts"));
 const db=new Database(":memory:");
 try{for(const row of vectors){
  const oracle=db.query("select ?1 >= ((?2 + 1048575) / 1048576) as admitted").get(row.offeredMegabytes,row.bytes);
  let released=0,admitted=false;
  try{const release=await acquireOptimizerMemoryV1(row.bytes,new AbortController().signal,async()=>({megabytes:row.offeredMegabytes,release:()=>released++}),async()=>{});admitted=true;release();}catch{}
  expect(admitted,row.id).toBe(row.admitted);expect(Boolean(oracle.admitted),row.id).toBe(row.admitted);expect(released,row.id).toBe(1);
 }}finally{db.close();}
});
