import {test,expect} from "bun:test";
import {mkdtemp,mkdir,readFile,writeFile,rm,chmod,symlink} from "node:fs/promises";
import {join} from "node:path";
import {alignmentClosureV1,alignmentPinsV1,alignmentReadV1,alignmentSettlerV1} from "./align-snapshot-settle.ts";
import {captureCheckoutSnapshotV1,readCheckoutSnapshotRowsV1,verifyCheckoutSnapshotV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import cases from "./align-snapshot-cases.json" with {type:"json"};

const sha=(text:string)=>new Bun.CryptoHasher("sha256").update(text).digest("hex");
test("older receipt rosters use parent bytes and unlisted authored tests remain guarded",()=>{
 const ledger=new Map([["base",sha("old-base")],["shared",sha("parent")],["energy",sha("parent-energy")]]),authored=[{path:"base",sha256:sha("new-base")},{path:"test",sha256:sha("new-test")}];
 const rosters=new Map([["norm",new Map([["base",sha("old-base")],["shared",sha("parent")]])],["norm-eurocode",new Map([["shared",sha("parent")]])],["norm-energy",new Map([["energy",sha("older-energy")]])]]);
 const closure=alignmentClosureV1(ledger,rosters,authored);expect(closure.get("base")).toBe(sha("new-base"));expect(closure.get("energy")).toBe(sha("parent-energy"));expect(closure.has("test")).toBe(false);
 rosters.get("norm-eurocode")!.set("shared",sha("wrong"));expect(()=>alignmentClosureV1(ledger,rosters,authored)).toThrow("Parent receipt row mismatch");
 rosters.get("norm-eurocode")!.set("shared",sha("parent"));rosters.get("norm-energy")!.set("base",sha("older"));expect(()=>alignmentClosureV1(ledger,rosters,authored)).toThrow("overlaps retained component");
});
for(const row of cases)test(`snapshot alignment ${row.name}`,async()=>{
 const home=await mkdtemp(join(import.meta.dirname,"🗑️generated/alignment-test-")),parent=join(home,"parent"),live=join(home,"live"),stage=join(home,"stage"),signal=new AbortController();
 const pins=[{path:"framework/dep.rs",sha256:sha("held")}],authored=[{path:"artifacts/din.rs",sha256:sha("fixed")}],ledger=new Map([[pins[0]!.path,pins[0]!.sha256]]);
 try{
  for(const root of [parent,live,stage]){await mkdir(join(root,"framework"),{recursive:true});await mkdir(join(root,"artifacts"),{recursive:true});}
  await writeFile(join(parent,pins[0]!.path),"held");await writeFile(join(live,authored[0]!.path),"fixed");await writeFile(join(stage,authored[0]!.path),"fixed");await writeFile(join(stage,pins[0]!.path),"new framework");
  if(row.change==="ledger")ledger.set(pins[0]!.path,sha("wrong"));
  if(row.change==="parent")await writeFile(join(parent,pins[0]!.path),"wrong");
  if(row.change==="live")await writeFile(join(live,authored[0]!.path),"wrong");
  if(row.change==="stage")await writeFile(join(stage,authored[0]!.path),"wrong");
  if(row.change==="executable"&&process.platform!=="win32")await chmod(join(stage,pins[0]!.path),0o755);
  if(row.change==="cancel")signal.abort(Error("cancelled"));
  const run=async()=>{alignmentPinsV1(pins,ledger,authored);return alignmentSettlerV1({parent,workspace:live,pins,authored})({stage,files:row.change==="missing"?[authored[0]!.path]:[pins[0]!.path,authored[0]!.path],signal:signal.signal});};
  if(row.success){expect(await run()).toEqual([pins[0]!.path]);expect(await readFile(join(stage,pins[0]!.path),"utf8")).toBe("held");expect(await readFile(join(stage,authored[0]!.path),"utf8")).toBe("fixed");expect(await readFile(join(live,authored[0]!.path),"utf8")).toBe("fixed");}
  else if(row.change==="executable"&&process.platform==="win32")expect(await run()).toEqual([pins[0]!.path]);else await expect(run()).rejects.toThrow();
 }finally{await rm(home,{recursive:true,force:true});}
});

test("unsafe and symbolic paths cannot escape alignment roots",async()=>{
 const signal=new AbortController().signal;
 expect(()=>alignmentPinsV1([{path:"../outside",sha256:sha("x")}],new Map(),[{path:"din",sha256:sha("x")}])).toThrow();
 expect(()=>alignmentPinsV1([{path:"a",sha256:sha("x")}],new Map([["a",sha("x")]]),[{path:"a",sha256:sha("x")}])).toThrow();
 await expect(alignmentReadV1(import.meta.dirname,"../outside",signal)).rejects.toThrow();
 if(process.platform!=="win32"){
  const home=await mkdtemp(join(import.meta.dirname,"🗑️generated/alignment-link-"));
  try{await mkdir(join(home,"parent"));await writeFile(join(home,"outside"),"x");await symlink(join(home,"outside"),join(home,"parent","linked"));await expect(alignmentReadV1(join(home,"parent"),"linked",signal)).rejects.toThrow();}finally{await rm(home,{recursive:true,force:true});}
 }
});

test("official capture rehashes the settled bytes and seals the declared authored files",async()=>{
 const home=await mkdtemp(join(import.meta.dirname,"🗑️generated/alignment-capture-")),parent=join(home,"parent"),live=join(home,"live"),state=join(home,"state"),controller=new AbortController();
 const pins=[{path:"framework/dep.rs",sha256:sha("held")}],authored=[{path:"artifacts/din.rs",sha256:sha("fixed")}];
 try{
  for(const root of [parent,live]){await mkdir(join(root,"framework"),{recursive:true});await mkdir(join(root,"artifacts"),{recursive:true});}
  await writeFile(join(parent,pins[0]!.path),"held");await writeFile(join(live,pins[0]!.path),"new framework");await writeFile(join(live,authored[0]!.path),"fixed");
  const snapshot=await captureCheckoutSnapshotV1({workspace:live,state,entries:["framework","artifacts"],signal:controller.signal,retention:{minimumFreeBytes:0},observation:{now:()=>Date.now()+60000,sleep:async()=>{},sleepSync:()=>{},onRetry:()=>{},onSettle:()=>{}},settle:alignmentSettlerV1({parent,workspace:live,pins,authored})});
  const rows=await readCheckoutSnapshotRowsV1(snapshot.root);expect(rows.get(pins[0]!.path)).toBe(pins[0]!.sha256);expect(rows.get(authored[0]!.path)).toBe(authored[0]!.sha256);expect((await verifyCheckoutSnapshotV1(snapshot.root,{signal:controller.signal})).ok).toBe(true);expect(await readFile(join(live,pins[0]!.path),"utf8")).toBe("new framework");
 }finally{await rm(home,{recursive:true,force:true});}
});
