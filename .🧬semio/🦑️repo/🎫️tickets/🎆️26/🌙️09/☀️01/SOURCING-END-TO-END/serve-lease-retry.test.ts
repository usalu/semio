import {expect,test} from "bun:test";
import Ajv from "ajv";
import cases from "./serve-lease-retry-cases.json";
import {waitForOneServeLeaseV1} from "./serve-lease-retry.ts";
import {prepareServeLeaseCheckerV1} from "./serve-lease-checker-loader.ts";
import {readFileSync} from "node:fs";
import {join} from "node:path";

test("only absent serving leases retry within the bound",async()=>{
 const ajv=new Ajv();
 expect(ajv.validate({type:"array",items:{type:"object",required:["name","counts","expected","reads"],additionalProperties:false,properties:{name:{type:"string"},counts:{type:"array",items:{type:"integer",minimum:0}},expected:{enum:["accept","duplicate","timeout"]},reads:{type:"integer",minimum:1}}}},cases)).toBe(true);
 for(const row of cases){
  let at=0,reads=0;
  const result=await waitForOneServeLeaseV1(()=>Array.from({length:row.counts[Math.min(reads++,row.counts.length-1)]!},(_,i)=>i),{timeoutMs:3,intervalMs:1,now:()=>at,sleep:async n=>{at+=n;}}).then(()=>"accept",error=>error.message);
  expect(result,row.name).toBe(row.expected);expect(reads,row.name).toBe(row.reads);
 }
});

test("read errors and cancellation are propagated",async()=>{
 await expect(waitForOneServeLeaseV1(()=>{throw Error("read-error");},{timeoutMs:3,intervalMs:1})).rejects.toThrow("read-error");
 const controller=new AbortController();controller.abort();
 await expect(waitForOneServeLeaseV1(()=>[],{timeoutMs:3,intervalMs:1,signal:controller.signal})).rejects.toThrow();
});

test("preserved checker wiring retries the exact lease filter without running the browser",async()=>{
 const generated=join(import.meta.dir,"🗑️generated"),helper=join(import.meta.dir,"serve-lease-retry.ts"),source=readFileSync(join(generated,"check-sourcing-dev-browser.ts"),"utf8");
 const code=prepareServeLeaseCheckerV1(source,generated,helper);
 expect(()=>prepareServeLeaseCheckerV1(source+"\n",generated,helper)).toThrow("checker changed");
 expect(code).toContain(JSON.stringify(generated));
 expect(code).toContain("activationComponentDigestV1");
 expect(code).toContain("readServeInstanceLeaseV1(layout)");
 const part=code.slice(code.indexOf("const lease = await waitForOneServeLeaseV1"),code.indexOf("const layout = serveInstanceLayoutV1"));
 let at=0,reads=0;
 const filtered=[{variant:"sourcing",origin:"http://127.0.0.1:6001",state:"serving",pid:42}];
 const other={variant:"sourcing",origin:"http://127.0.0.1:6002",state:"serving",pid:9};
 const wait=(read:()=>readonly unknown[])=>waitForOneServeLeaseV1(read,{timeoutMs:3,intervalMs:1,now:()=>at,sleep:async n=>{at+=n;}});
 const run=new Function("waitForOneServeLeaseV1","listServeInstancesV1","root","url",`return (async()=>{${part};return lease;})()`);
 expect(await run(wait,()=>++reads<3?[other]:[other,...filtered],"/workspace",{origin:"http://127.0.0.1:6001"})).toEqual(filtered[0]);
 expect(reads).toBe(3);
 expect(()=>new Bun.Transpiler({loader:"ts",target:"bun"}).transformSync(code)).not.toThrow();
});

test("source cut is validated and shared by discovery and layout",async()=>{
 const generated=join(import.meta.dir,"🗑️generated"),helper=join(import.meta.dir,"serve-lease-retry.ts"),source=readFileSync(join(generated,"check-sourcing-dev-browser.ts"),"utf8"),digest="ab".repeat(32);
 const code=prepareServeLeaseCheckerV1(source,generated,helper,digest);
 expect(code).toContain(`const sourceCut = {version: 1, sourceDigest: ${JSON.stringify(digest)}};`);
 expect(code).toContain('listServeInstancesV1(root, "prototype", undefined, sourceCut)');
 expect(code).toContain('serveInstanceLayoutV1(root, lease.owner, "sourcing", "prototype", sourceCut)');
 const begin=code.indexOf("const sourceCut ="),end=code.indexOf("const receipt =",begin);
 const wiring=code.slice(begin,end).replace(/^const \{waitForOneServeLeaseV1\} = await import\([^\n]+\);\n/m,"");
 let discoveryCut:unknown,layoutCut:unknown;
 const run=new Function("waitForOneServeLeaseV1","listServeInstancesV1","serveInstanceLayoutV1","root","url",`return (async()=>{${wiring};return layout;})()`);
 await run(async(read:()=>unknown)=>read(),(_root:unknown,_profile:unknown,_filter:unknown,cut:unknown)=>{discoveryCut=cut;return [{variant:"sourcing",origin:"http://localhost",state:"serving",owner:"owner"}];},(_root:unknown,_owner:unknown,_variant:unknown,_profile:unknown,cut:unknown)=>{layoutCut=cut;return {};},"/workspace",{origin:"http://localhost"});
 expect(discoveryCut).toEqual({version:1,sourceDigest:digest});
 expect(layoutCut).toBe(discoveryCut);
 expect(()=>new Bun.Transpiler({loader:"ts",target:"bun"}).transformSync(code)).not.toThrow();
 for(const invalid of ["", "A".repeat(64), "a".repeat(63), "a".repeat(65), "g".repeat(64)])expect(()=>prepareServeLeaseCheckerV1(source,generated,helper,invalid)).toThrow("Invalid source cut digest");
 const unscoped=prepareServeLeaseCheckerV1(source,generated,helper);
 expect(unscoped).toContain('listServeInstancesV1(root, "prototype")');
 expect(unscoped).toContain('serveInstanceLayoutV1(root, lease.owner, "sourcing", "prototype")');
 expect(unscoped).not.toContain('const sourceCut =');
});
