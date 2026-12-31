import { Database } from "bun:sqlite";
import bounds from "./bim-pages-bundle-bounds.vectors.json" with { type: "json" };
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdtemp, mkdir, open, rm, symlink, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { assemblePagesAcceptanceBundleV1, readPagesAcceptanceBundleV1, readPagesAcceptanceRecordV1 } from "./bim-pages-acceptance-bundle.mjs";

const hash = bytes => createHash("sha256").update(bytes).digest("hex");
const schema = "semio.bim.pages-acceptance-bundle/v1";

test("Pages evidence bundle pins all four distinct records and detects replacement", async () => {
  const parent = fileURLToPath(new URL("./🗑️generated/",import.meta.url));
  await mkdir(parent,{recursive:true});
  const directory = await mkdtemp(join(parent,"evidence-"));
  const file = join(directory,"acceptance.json");
  try {
    const records = {};
    for (const kind of ["browser","visual","speed","upgrade"]) {
      const bytes = Buffer.from(JSON.stringify({kind}));
      const path = `${kind}.json`;
      await writeFile(join(directory,path),bytes);
      records[kind] = {path,sha256:hash(bytes)};
    }
    const write = async (value) => {
      const bytes = Buffer.from(JSON.stringify(value));
      await writeFile(file,bytes);
      return hash(bytes);
    };
    const index = {schema,records};
    const pin = await write(index);
    const bundle = await readPagesAcceptanceBundleV1(file,pin);
    assert.deepEqual(Object.keys(bundle.records),["browser","visual","speed","upgrade"]);
    assert.equal(JSON.parse(bundle.records.speed.bytes).kind,"speed");
    await assert.rejects(readPagesAcceptanceBundleV1(file,"0".repeat(64)),/bundle digest/u);
    const abort = AbortSignal.abort(new Error("cancelled"));
    await assert.rejects(readPagesAcceptanceBundleV1(file,pin,abort),/cancelled/u);
    const escaped = await write({schema,records:{...records,browser:{...records.browser,path:"../browser.json"}}});
    await assert.rejects(readPagesAcceptanceBundleV1(file,escaped),/evidence path/u);
    const duplicate = await write({schema,records:{...records,browser:records.visual}});
    await assert.rejects(readPagesAcceptanceBundleV1(file,duplicate),/distinct evidence records/u);
    const unknown = await write({schema,records:{...records,ok:true}});
    await assert.rejects(readPagesAcceptanceBundleV1(file,unknown),/evidence bundle schema/u);
    const valid = await write(index);
    await writeFile(join(directory,"speed.json"),JSON.stringify({kind:"incomplete"}));
    await assert.rejects(readPagesAcceptanceBundleV1(file,valid),/evidence digest/u);
    await writeFile(join(directory,"speed.json"),JSON.stringify({kind:"speed"}));
    if (process.platform !== "win32") {
      await mkdir(join(directory,"links"));
      await symlink(join(directory,"browser.json"),join(directory,"links","browser.json"));
      const link = await write({schema,records:{...records,browser:{...records.browser,path:"links/browser.json"}}});
      await assert.rejects(readPagesAcceptanceBundleV1(file,link),/physical file/u);
    }
  } finally { await rm(directory,{recursive:true,force:true}); }
});

test("assembles an exclusive index from exact evidence beneath the same root", async () => {
  const parent = fileURLToPath(new URL("./🗑️generated/",import.meta.url));
  await mkdir(parent,{recursive:true});
  const directory = await mkdtemp(join(parent,"assemble-"));
  const file = join(directory,"acceptance.json");
  try {
    const paths = {};
    for (const kind of ["browser","visual","speed","upgrade"]) {
      paths[kind] = join(directory,kind+".json");
      await writeFile(paths[kind],JSON.stringify({kind}));
    }
    await assert.rejects(assemblePagesAcceptanceBundleV1(file,{...paths,visual:paths.browser}),/distinct evidence records/u);
    await assert.rejects(assemblePagesAcceptanceBundleV1(file,{...paths,visual:join(parent,"outside.json")}),/evidence path/u);
    const result = await assemblePagesAcceptanceBundleV1(file,paths);
    const verified = await readPagesAcceptanceBundleV1(file,result.indexSha256);
    assert.deepEqual(Object.keys(verified.records),Object.keys(paths));
    for (const [kind,path] of Object.entries(paths)) assert.equal(verified.records[kind].path,path);
    await assert.rejects(assemblePagesAcceptanceBundleV1(file,paths),/EEXIST/u);
  } finally { await rm(directory,{recursive:true,force:true}); }
});

test("bundle limits apply to every physical record and its index",async()=>{
 const parent=fileURLToPath(new URL("./🗑️generated/",import.meta.url));await mkdir(parent,{recursive:true});
 const directory=await mkdtemp(join(parent,"bounds-")),indexPath=join(directory,"bundle.json"),db=new Database(":memory:");
 try{
  const oracle=db.query("SELECT ? > 0 AND ? <= ? AS accepted");
  const baseline=Object.fromEntries(["browser","visual","speed","upgrade"].map(kind=>[kind,Buffer.from(JSON.stringify({kind}))]));
  for(const [kind,value] of Object.entries(baseline))await writeFile(join(directory,kind+".json"),value);
  for(const vector of bounds){
   for(const size of [vector.max,vector.max+1]){
    assert.equal(Boolean(oracle.get(size,size,vector.max).accepted),size===vector.max);
    if(vector.kind==="index"){
     if(size===vector.max){
      const records=Object.fromEntries(Object.entries(baseline).map(([kind,value])=>[kind,{path:kind+".json",sha256:hash(value)}]));
      const data=Buffer.from(JSON.stringify({schema,records}).padEnd(size," "));await writeFile(indexPath,data);
      assert.equal(Object.keys((await readPagesAcceptanceBundleV1(indexPath,hash(data))).records).length,4);
     }else{
      const file=await open(indexPath,"w");await file.truncate(size);await file.close();
      await assert.rejects(readPagesAcceptanceBundleV1(indexPath,hash(Buffer.alloc(size))),/bounded/i);
     }
    }else{
     const path=join(directory,vector.kind+".json"),file=await open(path,"w");await file.truncate(size);await file.close();
     const records=Object.fromEntries(Object.entries(baseline).map(([kind,value])=>[kind,{path:kind+".json",sha256:hash(kind===vector.kind?Buffer.alloc(size):value)}]));
     const index=Buffer.from(JSON.stringify({schema,records}));await writeFile(indexPath,index);
     if(size===vector.max){
      assert.equal((await readPagesAcceptanceBundleV1(indexPath,hash(index))).records[vector.kind].bytes.length,size);
      assert.equal((await readPagesAcceptanceRecordV1(path,vector.kind)).length,size);
     }
     else {
      await assert.rejects(readPagesAcceptanceBundleV1(indexPath,hash(index)),/bounded/i);
      await assert.rejects(readPagesAcceptanceRecordV1(path,vector.kind),/bounded/i);
      await assert.rejects(readPagesAcceptanceRecordV1(path,vector.kind,AbortSignal.abort(new Error("cancelled"))),/cancelled/i);
      const input=Object.fromEntries(Object.keys(baseline).map(kind=>[kind,join(directory,kind+".json")]));
      await assert.rejects(assemblePagesAcceptanceBundleV1(join(directory,"new.json"),input),/bounded/i);
     }
     await writeFile(path,baseline[vector.kind]);
    }
   }
  }
 }finally{db.close();await rm(directory,{recursive:true,force:true});}
});
