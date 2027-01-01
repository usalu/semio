import { test, expect } from "bun:test";
import { createHash } from "node:crypto";
import { CheckoutRowTableV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/📦️row-table/🟦️.ts";
import { bimCandidateLedgerV1,publishBimCandidateReceiptV1,restoreCandidateDependencyLinksV1,withCandidateDependencyLinksV1 } from "./bim-candidate-ledger.ts";
import fixture from "./bim-candidate-ledger.vectors.json";
import { mkdir, mkdtemp, readFile, readlink, readdir, rm, symlink, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { withCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
const sha=(x:string)=>createHash("sha256").update(x).digest("hex");
const rows=(items:any[])=>CheckoutRowTableV1.from(items.map(row=>row.kind==="file"?{kind:"file",path:row.path,sha256:sha(row.content),bytes:Buffer.byteLength(row.content),executable:row.executable}:row)).sort();
const make=()=>{const entries=fixture.changes.map(row=>({path:row.path,op:row.op,base:row.base===null?null:sha(row.base),after:row.op==="write"?sha(row.after!):null,area:"fixture"}));return {stage:{version:1,id:"fixture",lane:"fixture",title:"fixture",bases:{},deletes:[]},entries,bytes:new Map(fixture.changes.filter(x=>x.op==="write").map(x=>[x.path,new TextEncoder().encode(x.after!)]))} as any;};
test("preserves links and mode while applying exact net changes",async()=>{const baseline=rows(fixture.baseline),before=baseline.text(),expected=rows(fixture.expected);const result=await bimCandidateLedgerV1(baseline,make());expect(result).toEqual({digest:fixture.digest,entries:fixture.entries});expect(result.digest).toBe(sha(expected.text()));expect(baseline.text()).toBe(before);});
test("rejects stale preimages, tampering, duplicate changes and link traversal",async()=>{for(const modify of [(x:any)=>x.entries[0].base="0".repeat(64),(x:any)=>x.bytes.set("a/old",new Uint8Array([0])),(x:any)=>x.entries.push(x.entries[0]),(x:any)=>{x.entries.push({path:"link/child",op:"write",base:null,after:sha("x"),area:"x"});x.bytes.set("link/child",new TextEncoder().encode("x"));}]){const x=make();modify(x);await expect(bimCandidateLedgerV1(rows(fixture.baseline),x)).rejects.toThrow();}const controller=new AbortController();controller.abort();await expect(bimCandidateLedgerV1(rows(fixture.baseline),make(),controller.signal)).rejects.toThrow();});

test("refuses an ancestor file even when a sibling sorts between it and its child",async()=>{const b=rows([{kind:"file",path:"a",content:"a",executable:false},{kind:"file",path:"a-b",content:"b",executable:false}]);const x={stage:{},entries:[{path:"a/x",op:"write",base:null,after:sha("x"),area:"x"}],bytes:new Map([["a/x",new TextEncoder().encode("x")]])} as any;await expect(bimCandidateLedgerV1(b,x)).rejects.toThrow();});

test("native expectedDigest admits the derived checkout and refuses a mismatch",async()=>{const generated=join(import.meta.dirname,"🗑️generated");await mkdir(generated,{recursive:true});const root=await mkdtemp(join(generated,"cl-")),workspace=join(root,"w");await mkdir(join(workspace,"a"),{recursive:true});await mkdir(join(workspace,"z"),{recursive:true});await writeFile(join(workspace,"a","old"),"new");await writeFile(join(workspace,"z","new"),"added");const base=rows(fixture.baseline.filter(x=>x.kind!=="link").map(x=>({...x,executable:false})));const expected=await bimCandidateLedgerV1(base,make());const request={workspace,state:join(root,"state"),entries:expected.entries,settle:false as const,environment:{...process.env,SEMIO_LAND_CACHE:root},expectedDigest:expected.digest};try{await withCheckoutSnapshotV1(request,async snapshot=>{expect(snapshot.digest).toBe(expected.digest);});let called=false;await expect(withCheckoutSnapshotV1({...request,expectedDigest:"0".repeat(64),fresh:true},async()=>{called=true;})).rejects.toThrow();expect(called).toBe(false);}finally{await rm(root,{recursive:true,force:true});}},30000);

test("publishes only a complete new candidate receipt when cancelled and duplicate writers refuse",async()=>{
 const generated=join(import.meta.dirname,"🗑️generated"),root=await mkdtemp(join(generated,"cr-"));
 const output=join(root,"receipt.json"),signal=new AbortController().signal;
 try{
  await expect(publishBimCandidateReceiptV1(output,{digest:fixture.digest},AbortSignal.abort())).rejects.toThrow();
  expect(await readdir(root)).toEqual([]);
  const results=await Promise.allSettled([
   publishBimCandidateReceiptV1(output,{digest:fixture.digest},signal),
   publishBimCandidateReceiptV1(output,{digest:fixture.digest},signal),
  ]);
  expect(results.map(result=>result.status).sort()).toEqual(["fulfilled","rejected"]);
  expect(JSON.parse(await readFile(output,"utf8"))).toEqual({digest:fixture.digest});
  expect(await readdir(root)).toEqual(["receipt.json"]);
 }finally{await rm(root,{recursive:true,force:true});}
});

test("restores literal missing and mismatched dependency links without traversing or replacing other entries",async()=>{
 const root=await mkdtemp(join(import.meta.dirname,"🗑️generated","links-"));
 try {
  await mkdir(join(root,"pkg"));await symlink("wrong",join(root,"pkg","node_modules"));
  const baseline=rows([{kind:"link",path:"node_modules",target:"/missing/provider"},{kind:"link",path:"pkg/node_modules",target:"/missing/other"}]);
  await restoreCandidateDependencyLinksV1(root,baseline);
  expect(await readlink(join(root,"node_modules"))).toBe("/missing/provider");
  expect(await readlink(join(root,"pkg","node_modules"))).toBe("/missing/other");
  await rm(join(root,"node_modules"));await writeFile(join(root,"node_modules"),"keep");
  await expect(restoreCandidateDependencyLinksV1(root,baseline)).rejects.toThrow();
  expect(await readFile(join(root,"node_modules"),"utf8")).toBe("keep");
  await rm(join(root,"node_modules"));await rm(join(root,"pkg"),{recursive:true});await symlink("/tmp",join(root,"pkg"));
  await expect(restoreCandidateDependencyLinksV1(root,baseline)).rejects.toThrow();
 }finally{await rm(root,{recursive:true,force:true});}
});

test("native candidate capture retains a restored dangling dependency link",async()=>{
 const base=await mkdtemp(join(import.meta.dirname,"🗑️generated","lc-")),workspace=join(base,"w");
 try{await mkdir(workspace);const baseline=rows([{kind:"link",path:"node_modules",target:"/missing/candidate-provider"}]);const expected=await bimCandidateLedgerV1(baseline,{stage:{},entries:[],bytes:new Map()} as any);await restoreCandidateDependencyLinksV1(workspace,baseline);await withCheckoutSnapshotV1({workspace,state:join(base,"state"),entries:expected.entries,omitGeneratedOutputs:true,settle:false,environment:{...process.env,SEMIO_LAND_CACHE:base},expectedDigest:expected.digest},async snapshot=>{expect(snapshot.digest).toBe(expected.digest);expect(await readlink(join(snapshot.root,"node_modules"))).toBe("/missing/candidate-provider");});}finally{await rm(base,{recursive:true,force:true});}
},30000);

test("projects the captured dependency link over a real overlay directory and restores it", async () => {
 const base = await mkdtemp(join(import.meta.dirname, "🗑️generated", "ol-"));
 const workspace = join(base, "w"), dependency = join(workspace, "hub", "node_modules");
 const provider = join(base, "provider"), target = join(provider, "node_modules");
 try {
  await mkdir(dependency, { recursive: true });
  await mkdir(target, { recursive: true });
  await writeFile(join(dependency, "marker"), "overlay only");
  const baseline = rows([{ kind: "link", path: "hub/node_modules", target }]);
  const expected = await bimCandidateLedgerV1(baseline, { stage: {}, entries: [], bytes: new Map() } as any);
  const scope = (body: () => Promise<unknown>) => withCandidateDependencyLinksV1(workspace, baseline, undefined, body);
  await scope(async () => {
   expect(await readlink(dependency)).toBe(target);
   await withCheckoutSnapshotV1({workspace,state:join(base,"state"),entries:expected.entries,omitGeneratedOutputs:true,settle:false,environment:{...process.env,SEMIO_LAND_CACHE:base},expectedDigest:expected.digest},async snapshot=>{
    expect(snapshot.digest).toBe(expected.digest);
    expect(await readlink(join(snapshot.root,"hub","node_modules"))).toBe(target);
   });
  });
  expect(await readFile(join(dependency, "marker"), "utf8")).toBe("overlay only");
  await expect(scope(async () => { throw Error("cancel capture"); })).rejects.toThrow("cancel capture");
  expect(await readFile(join(dependency, "marker"), "utf8")).toBe("overlay only");
  expect(await readdir(workspace)).toEqual(["hub"]);
 } finally { await rm(base, { recursive: true, force: true }); }
}, 30000);

test("rolls back earlier dependency projections if a later entry cannot be replaced", async () => {
 const root = await mkdtemp(join(import.meta.dirname, "🗑️generated", "ol-"));
 try {
  await mkdir(join(root, "first", "node_modules"), { recursive: true });
  await mkdir(join(root, "second"));
  await writeFile(join(root, "first", "node_modules", "keep"), "directory");
  await writeFile(join(root, "second", "node_modules"), "file");
  const baseline = rows([
   { kind: "link", path: "first/node_modules", target: "/frozen/first" },
   { kind: "link", path: "second/node_modules", target: "/frozen/second" },
  ]);
  let entered = false;
  await expect(withCandidateDependencyLinksV1(root, baseline, undefined, async () => { entered = true; })).rejects.toThrow("Unsafe dependency overlay entry");
  expect(entered).toBe(false);
  expect(await readFile(join(root, "first", "node_modules", "keep"), "utf8")).toBe("directory");
  expect(await readFile(join(root, "second", "node_modules"), "utf8")).toBe("file");
  expect((await readdir(root)).sort()).toEqual(["first", "second"]);
 } finally { await rm(root, { recursive: true, force: true }); }
});
