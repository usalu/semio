import { test, expect } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import fixture from "./vite-parent-capacity.json";
const repo = process.cwd();
const lib = resolve(repo, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const { withRootCommandCapacityV1 } = await import(join(lib, "🌡️host-capacity/🟦️.ts"));
const { withCapturedReleaseViteCapacityV1, capturedReleaseVitePriorV1 } = await import(resolve(repo,"🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🚀️release/🌐️vite-memory/🟦️.ts"));
const { readHostCapacityPolicyV1 } = await import(resolve(repo,"🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts"));
const policyInput = await Bun.file(join(lib,"🔣️policy.json")).json();
const policy = readHostCapacityPolicyV1({...policyInput.hostCapacity,wait:{...policyInput.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0}});
const sample = async () => ({ host: {version:1,atMs:Date.now(),platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes:9000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:100,openFilesMaximum:245760,attachedImages:null},swappedOutMegabytes:0 });
const base=resolve(import.meta.dirname,"🗑️generated");
mkdirSync(base,{recursive:true});

test("inherited stage capacity checks actual parent, cancellation and release", async () => {
  const ajv=new Ajv();
  const valid=ajv.compile({type:"object",required:["cases"],properties:{cases:{type:"array",items:{type:"object",required:["name","parentMiB","phaseMiB","expected"],properties:{name:{type:"string"},parentMiB:{type:"integer"},phaseMiB:{type:"integer"},expected:{enum:["started","refused","cancelled"]}}}}}});
  expect(valid(fixture), JSON.stringify(valid.errors)).toBe(true);
  const db=new Database(":memory:");
  try {
    for(const row of fixture.cases) {
      expect(capturedReleaseVitePriorV1(policy)).toBe(row.phaseMiB);
      const oracle=db.query("SELECT ?1 >= ?2 AS fits").get(row.parentMiB,row.phaseMiB) as {fits:number};
      expect(Boolean(oracle.fits)).toBe(row.expected!=="refused");
      const directory=mkdtempSync(join(base,"vite-capacity-"));
      const environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory,LANG:"en_US.UTF-8"};
      const stop=new AbortController();
      let entered=false;
      try {
        await withRootCommandCapacityV1("root:release",async admitted=>{
          const child={...environment,...admitted};
          const result=await withCapturedReleaseViteCapacityV1({environment:child,directory,policy,sample,write:()=>{},signal:stop.signal},async signal=>{
            entered=true;
            expect(child.SEMIO_HOST_CAPACITY_GRANT).toBeTruthy();
            const ids=readdirSync(join(directory,"grants")).filter((name:string)=>name.endsWith(".json")).map((name:string)=>JSON.parse(readFileSync(join(directory,"grants",name),"utf8")).id);
            expect(ids).toEqual([child.SEMIO_HOST_CAPACITY_GRANT]);
            if(row.expected==="cancelled"){stop.abort();signal.throwIfAborted();}
            return "started";
          }).catch(error=>{ if(row.expected==="cancelled")return "cancelled"; if(row.expected==="refused") { expect(error).toMatchObject({retryable:true,resource:"host-memory",requiredMegabytes:row.phaseMiB,availableMegabytes:row.parentMiB,cause:{resource:"host-memory",requiredMegabytes:row.phaseMiB,availableMegabytes:row.parentMiB}}); return "refused"; } throw error; });
          expect(result ?? "refused").toBe(row.expected);
          expect(entered).toBe(row.expected!=="refused");
        },{environment,directory,policy,sample,write:()=>{},megabytes:row.parentMiB});
        expect(readdirSync(join(directory,"grants")).filter((name:string)=>name.endsWith(".json"))).toEqual([]);
      } finally { rmSync(directory,{recursive:true,force:true}); }
    }
  } finally {db.close();}
});

test("a parent resized during a running phase cancels the phase before it can finish", async () => {
  const directory=mkdtempSync(join(base,"vite-shrink-"));
  const environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory,LANG:"en_US.UTF-8"};
  let interrupted=false, entered!:()=>void;
  const started=new Promise<void>(resolve=>{entered=resolve;});
  try {
    await withRootCommandCapacityV1("root:release",async admitted=>{
      const child={...environment,...admitted};
      const phase=withCapturedReleaseViteCapacityV1({environment:child,directory,policy,sample,write:()=>{}},async signal=>{
        entered();
        return await new Promise<string>(resolve=>{
          signal.addEventListener("abort",()=>{interrupted=true;resolve("aborted");},{once:true});
          setTimeout(()=>resolve("unprotected"),200);
        });
      });
      await started;
      const path=join(directory,"grants",child.SEMIO_HOST_CAPACITY_GRANT+".json");
      const grant=JSON.parse(readFileSync(path,"utf8"));
      grant.reservedMegabytes=2048;
      writeFileSync(path,JSON.stringify(grant));
      const error=await phase.then(()=>undefined,error=>error);
      expect(interrupted).toBe(true);
      expect(error).toMatchObject({retryable:true,resource:"host-memory"});
    },{environment,directory,policy,sample,write:()=>{},megabytes:2816});
  } finally {rmSync(directory,{recursive:true,force:true});}
});

test("captured release Vite routes through the admitted phase and carries its signal", async () => {
  const ts = (await import("typescript")).default;
  const path = resolve(repo,"🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/📜️script.ts");
  const source = ts.createSourceFile(path,await Bun.file(path).text(),ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);
  expect(source.parseDiagnostics).toHaveLength(0);
  const gates: any[]=[];
  const visit=(node:any) => {
    if(ts.isConditionalExpression(node) && node.condition.getText(source)==="this.capturedVite" && node.whenTrue.getText(source).includes("withCapturedReleaseViteCapacityV1")) gates.push(node);
    ts.forEachChild(node,visit);
  };
  visit(source);
  expect(gates).toHaveLength(1);
  expect(gates[0].whenTrue.getText(source)).toContain("build");
  expect(gates[0].whenFalse.getText(source)).toContain("build");
  const builders:any[]=[];
  const visitBuilder=(node:any) => {
    if(ts.isVariableDeclaration(node) && node.name.getText(source)==="build" && node.initializer && ts.isArrowFunction(node.initializer)) builders.push(node.initializer);
    ts.forEachChild(node,visitBuilder);
  };
  visitBuilder(source);
  expect(builders).toHaveLength(1);
  const call=builders[0].body;
  expect(ts.isCallExpression(call) && call.expression.getText(source)==="buildViteArtifact").toBe(true);
  const options=call.arguments[0];
  expect(ts.isObjectLiteralExpression(options)).toBe(true);
  const signal=options.properties.find((item:any)=>item.name?.getText(source)==="signal");
  expect(signal?.getText(source)).toBe("signal");
  const environment=options.properties.find((item:any)=>item.name?.getText(source)==="environment");
  expect(environment?.getText(source)).toContain("...grant");
});

test("missing and bypassed parent cannot start captured Vite", async () => {
  for (const environment of [{}, {SEMIO_HOST_CAPACITY:"off"}]) {
    let entered=false;
    await expect(withCapturedReleaseViteCapacityV1({environment,policy,write:()=>{}},async()=>{entered=true;return "started";})).rejects.toThrow("authenticated live parent");
    expect(entered).toBe(false);
  }
});
