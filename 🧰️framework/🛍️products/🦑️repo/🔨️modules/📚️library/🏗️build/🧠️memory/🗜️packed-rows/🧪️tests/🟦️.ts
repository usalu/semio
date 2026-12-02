/** 🗜️ Contract: the rows of the graph owner memo are packed as numbers of a never-clearing row store; every row comes back byte-equal (an independent Python oracle computes the text digests of the same rows), the plan bytes the admission memo writes from packed entries equal the bytes of the committed fixture captured from the unpacked path, a reference check on the numbers answers what the row objects answer, and one packed row costs less heap than the declared law, measured with bun:jsc heap statistics on a synthetic workspace.
 * @see ../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {heapStats} from "bun:jsc";
import {createHash} from "node:crypto";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {createOwnerFactsPagesV1,type PagedOwnerEntryV1} from "../../../🕸️graph/📥️load/📚️owner-facts-pages/🟦️.ts";
import {packAdmissionMemoV1,writeAdmissionMemoV1} from "../../../🕸️graph/📥️load/🧠️admission-memo/🟦️.ts";
import {PACKED_ROW_LAW_V1 as law,createPackedRowListBuilderV1,createPackedRowStoreV1,packRowListV1} from "../🟨️.mjs";
import fixture from "./🧫️fixtures/🔣️.json";

import {createArenaStringTableV1} from "../../../👁️observation/🔢️row-table/🟨️.mjs";
import {createTakenMemoV1,createPathRowMatcherV1} from "../../../🕸️graph/📥️inference/📦️project-nodes/♻️taken-memo/🟨️.mjs";
import {workspace,type Row} from "./🧰️synthetic/🟦️.ts";
const sha=(text:string|Buffer)=>createHash("sha256").update(text).digest("hex");

test("every row comes back with the byte-equal text the independent Python oracle computes, equal rows share one number, and no row is made until asked for",()=>{
 const table=createPackedRowStoreV1(),rows=workspace(8,24,5).flatMap(owner=>owner.rows),texts=rows.map(row=>JSON.stringify(row));
 const python=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️oracle/🐍️.py",import.meta.url))],{input:JSON.stringify(rows),encoding:"utf8"});
 expect(python.status).toBe(0);
 const oracle=JSON.parse(python.stdout) as {digests:string[];distinct:number;firstOfEach:number[]};
 const ids=rows.map(row=>table.put(row.kind,row.path,row.fact));
 const nested=new Set(rows.filter(row=>row.kind=="analysis").map(row=>JSON.stringify(row))).size*2;
 expect(new Set(ids).size).toBe(oracle.distinct);expect(table.size()).toBe(oracle.distinct+nested);
 ids.forEach((id,at)=>expect(id).toBe(ids[oracle.firstOfEach[at]!]!));
 ids.forEach((id,at)=>{
  const row=table.unpack(id) as Row;
  expect(JSON.stringify(row)).toBe(texts[at]);expect(sha(JSON.stringify(row))).toBe(oracle.digests[at]);
  expect(table.kindOf(id)).toBe(rows[at]!.kind);expect(table.pathOf(id)).toBe(rows[at]!.path);
 });
 expect(table.unpack(ids[2]!)).not.toBe(table.unpack(ids[2]!));
 const analysis=table.unpack(ids[2]!) as {fact:{nestedObservations:Row[]}};
 expect(analysis.fact.nestedObservations.map(row=>row.path.endsWith(".a")||row.path.endsWith(".d"))).toEqual([true,true]);
});

test("the arena text table returns every text it was given, one number per equal text, with directory prefixes and sha256 texts kept compactly",()=>{
 const sha=createHash("sha256").update("x").digest("hex"),texts=["","/","//","/a","/a/","/a/b","/a/b/","/a//b","/a/é😀/c.ts","a/b","C:\\w\\x",sha,sha.toUpperCase(),"0".repeat(64),"0".repeat(63),"\uFEFFx",'["a","b"]',"/w/"+sha,"/w/"+"x".repeat(5000)],table=createArenaStringTableV1();
 const ids=texts.map(text=>table.id(text));
 texts.forEach((text,at)=>{expect(table.text(ids[at]!)).toBe(text);expect(table.id(text)).toBe(ids[at]);});
 expect(new Set(ids).size).toBe(texts.length);
 const plain=createArenaStringTableV1(),flatPaths=Array.from({length:5000},(_,at)=>"/w/owner/src/deeply/nested/module/tree/dir-"+(at%10)+"/file-"+at+".ts");
 for(const path of flatPaths)plain.id(path);
 expect(plain.bytes()).toBeLessThan(flatPaths.reduce((sum,path)=>sum+path.length+64,0));
 expect(flatPaths.every(path=>plain.text(plain.id(path))===path)).toBe(true);
 expect(table.text(9999)).toBeUndefined();
});

const directory=()=>mkdtempSync(join(tmpdir(),"packed-owner-rows-"));
const memoBytes=async(packed:boolean)=>{
 const root=directory(),pages=createOwnerFactsPagesV1({residentCharacters:4000,maximumPageBytes:1<<30,directory:root,...packed?{rows:createPackedRowStoreV1()}:{}});
 try{
  const owners=workspace(fixture.syntheticOwners,fixture.rowsPerOwner,fixture.sharedRows),entries:PagedOwnerEntryV1[]=owners.map(owner=>({facts:owner.facts,rows:owner.rows}));
  const observations=[...new Map(owners.flatMap(owner=>owner.rows).map(row=>[JSON.stringify(row),row])).values()];
  for(const entry of entries)pages.admit(entry);
  if(packed){expect(pages.stats().packedEntries).toBe(entries.length);expect(Object.getOwnPropertyDescriptor(entries[0],"rows")?.get).toBeDefined();}
  const path=join(root,"memo.json"),admission={owners:[],files:[],targets:{},inputs:{},catalogProviders:[]};
  const memo=packAdmissionMemoV1({format:"a".repeat(64),scope:"s".repeat(8),admission,observations,owners:entries.map((entry,at)=>({suffix:owners[at]!.suffix,get facts(){return pages.facts(entry);},rows:entry.rows}))});
  expect(await writeAdmissionMemoV1(path,memo,1<<30)).toBe(true);
  const bytes=readFileSync(path);return{sha:sha(bytes),bytes:bytes.length,pages:pages.stats()};
 }finally{pages.close();rmSync(root,{recursive:true,force:true});}
};

test("the plan bytes written from packed owner entries equal the committed bytes captured from the unpacked path",async()=>{
 const unpacked=await memoBytes(false),packed=await memoBytes(true);
 expect({sha:unpacked.sha,bytes:unpacked.bytes}).toEqual({sha:fixture.memoSha256,bytes:fixture.memoBytes});
 expect({sha:packed.sha,bytes:packed.bytes}).toEqual({sha:fixture.memoSha256,bytes:fixture.memoBytes});
 expect(packed.pages.packedRows).toBe(fixture.syntheticOwners*(fixture.rowsPerOwner+fixture.sharedRows));
});

test("a reference check on the numbers answers what the row objects answer, a released entry stops counting, and a pages without a row store answers nothing",()=>{
 const root=directory(),packed=createOwnerFactsPagesV1({residentCharacters:1,maximumPageBytes:1<<30,directory:root,rows:createPackedRowStoreV1()}),plain=createOwnerFactsPagesV1({residentCharacters:1,maximumPageBytes:1<<30,directory:root});
 try{
  const owners=workspace(4,30,3),entry:PagedOwnerEntryV1={facts:owners[0]!.facts,rows:owners[0]!.rows},other:PagedOwnerEntryV1={facts:{},rows:owners[0]!.rows};
  const originals=[...entry.rows] as Row[];packed.admit(entry);plain.admit(other);
  expect(packed.rowCount(entry)).toBe(originals.length);expect(plain.rowCount(other)).toBeUndefined();expect(plain.references(other,()=>true)).toBeUndefined();
  for(const probe of [(kind:string,path:string)=>path==="/w/owner-0/src/é😀-3.ts",(kind:string,path:string)=>kind==="readdir"&&path.endsWith("-1.ts"),(kind:string)=>kind==="absent",(_:string,path:string)=>path==="/w/shared/é😀-2.ts"])
   expect(packed.references(entry,probe)).toBe(originals.some(row=>probe(row.kind,row.path)));
  expect(entry.rows).toEqual(originals);expect(entry.rows).toBe(entry.rows);
  packed.release(entry);expect(packed.rowCount(entry)).toBeUndefined();expect(packed.stats().packedEntries).toBe(0);
 }finally{packed.close();plain.close();rmSync(root,{recursive:true,force:true});}
});

test("the taken memo replays the rows it was given from numbers, retains and verifies those, and evicts exactly the owners the row matcher names",async()=>{
 const owners=workspace(6,30,4),seen:Row[][]=[],memo=createTakenMemoV1({holds:rows=>{seen.push([...rows] as Row[]);return true;},retain:rows=>{seen.push([...rows] as Row[]);},store:createPackedRowStoreV1()});
 for(const owner of owners)expect(memo.remember(owner.suffix,{key:"k",project:owner.facts,rows:owner.rows})).toBe(true);
 const replayed=await memo.replay(owners.map(owner=>({name:owner.suffix,key:"k"})));
 expect(replayed.map(each=>each.rows)).toEqual(owners.map(owner=>owner.rows));expect(replayed.map(each=>each.project)).toEqual(owners.map(owner=>owner.facts));
 expect(seen.length).toBe(owners.length*2);expect(seen[0]).toEqual(owners[0]!.rows);
 const paths=["/w/owner-2/src/é😀-1.ts","/w/owner-4/src/é😀-9.ts"],matches=createPathRowMatcherV1(paths),expected=owners.filter(owner=>owner.rows.some(matches)).length;
 expect(expected).toBeGreaterThan(0);expect(memo.evictReferencing(paths)).toBe(expected);expect(memo.size).toBe(owners.length-expected);
});

const measure=()=>{Bun.gc(true);Bun.gc(true);const stats=heapStats();return{bytes:stats.heapSize+stats.extraMemorySize,objects:stats.objectCount};};
test("one distinct packed row costs less heap than the declared law and the packed rows are far fewer heap objects than the same rows as live objects",()=>{
 const owners=law.syntheticOwners,rowsPer=law.rowsPerOwner;
 const generate=()=>workspace(owners,rowsPer,law.sharedRows).flatMap(owner=>owner.rows);
 const base=measure();let live:Row[]|undefined=generate();const after=measure(),liveBytes=after.bytes-base.bytes,liveObjects=after.objects-base.objects;live=undefined;
 const empty=measure();const table=createPackedRowStoreV1();
 for(const owner of workspace(owners,rowsPer,law.sharedRows))for(const row of owner.rows)table.put(row.kind,row.path,row.fact);
 const packed=measure(),packedBytes=packed.bytes-empty.bytes,packedObjects=packed.objects-empty.objects;
 const perRow=packedBytes/table.size();
 expect(perRow).toBeLessThanOrEqual(law.maximumHeapBytesPerRow);
 expect(liveBytes).toBeGreaterThan(0);
 expect(packedObjects*1000).toBeLessThanOrEqual(law.maximumObjectsPerThousandRows*table.size());
 expect(packedObjects*law.minimumObjectShrinkFactor).toBeLessThanOrEqual(liveObjects);
});

test("a packed row list built row by row reads back every row byte-equal, in order, by position, by window and by walk, and holds four bytes per row",()=>{
 const store=createPackedRowStoreV1(),rows=workspace(5,40,6).flatMap(owner=>owner.rows),builder=createPackedRowListBuilderV1(store);
 for(const row of rows)builder.push(row.kind,row.path,row.fact);
 const list=builder.finish();
 expect(builder.size()).toBe(rows.length);expect(list.length).toBe(rows.length);
 expect(list.ids.byteLength).toBe(rows.length*4);expect(new Set(list.ids).size).toBe(new Set(rows.map(row=>JSON.stringify(row))).size);
 expect([...list].map(row=>JSON.stringify(row))).toEqual(rows.map(row=>JSON.stringify(row)));
 expect(list.slice(3,9).map(row=>JSON.stringify(row))).toEqual(rows.slice(3,9).map(row=>JSON.stringify(row)));
 expect(list.slice().length).toBe(rows.length);expect(list.slice(rows.length-2,rows.length+5).length).toBe(2);expect(list.slice(5,5)).toEqual([]);
 for(const at of [0,1,7,rows.length-1]){expect(JSON.stringify(list.at(at))).toBe(JSON.stringify(rows[at]));expect(JSON.stringify(list.freshAt(at))).toBe(JSON.stringify(rows[at]));expect(list.kindAt(at)).toBe(rows[at]!.kind);expect(list.pathAt(at)).toBe(rows[at]!.path);}
 expect(list.at(rows.length)).toBeUndefined();expect(list.at(-1)).toBeUndefined();expect(list.freshAt(rows.length)).toBeUndefined();expect(list.kindAt(-1)).toBeUndefined();
 expect(list.at(2)).toBe(list.at(2));expect(list.freshAt(2)).not.toBe(list.freshAt(2));expect(list.slice(2,3)[0]).toBe(list.at(2));
 expect(list.some((kind,path)=>kind==="readdir"&&path.endsWith("-1.ts"))).toBe(rows.some(row=>row.kind==="readdir"&&row.path.endsWith("-1.ts")));expect(list.some(()=>false)).toBe(false);
 expect(JSON.stringify(list.rows())).toBe(JSON.stringify(rows));
 const again=packRowListV1(store,rows)!;expect(Array.from(again.ids)).toEqual(Array.from(list.ids));
 const empty=createPackedRowListBuilderV1(store).finish();expect(empty.length).toBe(0);expect([...empty]).toEqual([]);expect(empty.slice()).toEqual([]);
});

test("a packed row list of many rows grows its numbers by doubling and keeps the order across the growth",()=>{
 const store=createPackedRowStoreV1(),builder=createPackedRowListBuilderV1(store);
 for(let at=0;at<5000;at++)builder.push("exists","/w/"+at,at%2===0);
 const list=builder.finish();expect(list.length).toBe(5000);
 for(const at of [0,1023,1024,1025,4095,4096,4999])expect(list.pathAt(at)).toBe("/w/"+at);
});
