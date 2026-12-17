/** 🪶️ Contract: publishing the admission memo costs a few typed words per row reference and never a text or an object per reference: owners that name their rows by the numbers of the row store are indexed without making a row object, without serialising a row and without reading their `rows`; the memo they publish equals the one made from the row objects (an independent Python reader of the file names the same rows), a worker that restarts after a cut reads the persisted memo, seeds a fresh process and publishes byte for byte the same memo, and a write that is cut in the middle leaves the persisted memo whole.
 * @see ../../🟦️.ts */
import{expect,test}from"bun:test";
import{mkdtempSync,readdirSync,readFileSync,rmSync}from"node:fs";
import{spawnSync}from"node:child_process";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{Database}from"bun:sqlite";
import publicationSignalCases from"./🧫️publication.json";
import{createOwnerFactsPagesV1,type PagedOwnerEntryV1}from"../../../📚️owner-facts-pages/🟦️.ts";
import{createPackedRowStoreV1}from"../../../../../🧠️memory/🗜️packed-rows/🟨️.mjs";
import{workspace,type Row}from"../../../../../🧠️memory/🗜️packed-rows/🧪️tests/🧰️synthetic/🟦️.ts";
import{ownersOfAdmissionMemoV1,packAdmissionMemoV1,readAdmissionMemoV1,writeAdmissionMemoV1}from"../../🟦️.ts";

const format="b".repeat(64),scope="c".repeat(16),admission={owners:["o"],files:[],targets:{},inputs:{},catalogProviders:[]};
const directory=()=>mkdtempSync(join(tmpdir(),"bounded-memo-"));
const build=(root:string,owners:number,rowsPer:number,shared:number)=>{
 const store=createPackedRowStoreV1(),pages=createOwnerFactsPagesV1({residentCharacters:4000,maximumPageBytes:1<<30,directory:root,rows:store}),made=workspace(owners,rowsPer,shared);
 const entries:PagedOwnerEntryV1[]=made.map(owner=>({facts:owner.facts,rows:owner.rows}));
 for(const entry of entries)pages.admit(entry);
 return{store,pages,made,entries,observations:[...new Set(made.flatMap(owner=>owner.rows))]};
};
const python=(path:string)=>{
 const answer=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify({path}),encoding:"utf8",maxBuffer:1<<28});
 expect(answer.status).toBe(0);return JSON.parse(answer.stdout) as {version:number;observations:number;owners:{suffix:string;rows:string[]}[]};
};
const canonical=(value:unknown):string=>JSON.stringify(value,(_,field)=>field!==null&&typeof field==="object"&&!Array.isArray(field)?Object.fromEntries(Object.entries(field).sort(([a],[b])=>a<b?-1:a>b?1:0)):field);

test("owners named by the numbers of the row store are indexed without a row text, a row object or a read of their rows, and the memo equals the one made from the row objects",async()=>{
 const root=directory();try{
  const{store,pages,made,entries,observations}=build(root,120,150,30),refs=made.reduce((sum,owner)=>sum+owner.rows.length,0);
  let unpacked=0,texts=0;const counted=Object.freeze({...store,unpack:(id:number)=>{unpacked++;return store.unpack(id);},row:(id:number)=>{unpacked++;return store.row(id);}});
  const owners=entries.map((entry,at)=>({suffix:made[at]!.suffix,get facts(){return pages.facts(entry);},get rows():readonly unknown[]{throw Error("rows must not be read");},get ids(){return pages.rowIds(entry);},factsText(){return pages.text(entry);}}));
  const stringify=JSON.stringify;JSON.stringify=((...rest:Parameters<typeof JSON.stringify>)=>{texts++;return stringify(...rest);}) as typeof JSON.stringify;
  let numbered;try{numbered=packAdmissionMemoV1({format,scope,admission,observations,owners,store:counted});}finally{JSON.stringify=stringify;}
  expect(refs).toBe(120*180);expect(texts).toBeLessThanOrEqual(observations.length);expect(texts).toBeLessThan(refs/3);expect(unpacked).toBe(0);expect(numbered.observations.length).toBe(observations.length);
  const objects=packAdmissionMemoV1({format,scope,admission,observations,owners:made.map(owner=>({suffix:owner.suffix,facts:owner.facts,rows:owner.rows}))});
  expect(numbered.owners.map(owner=>owner.rows)).toEqual(objects.owners.map(owner=>owner.rows));expect(numbered.observations).toEqual(objects.observations);
  const left=join(root,"numbers.json"),right=join(root,"objects.json");
  for(const at of [0,1,57,119])expect(pages.text(entries[at]!)).toBe(JSON.stringify(made[at]!.facts));
  expect(pages.stats().paged).toBe(120);expect(pages.stats().resident).toBeLessThan(120);
  let parses=0;const parse=JSON.parse;JSON.parse=((...rest:Parameters<typeof JSON.parse>)=>{parses++;return parse(...rest);}) as typeof JSON.parse;
  try{expect(await writeAdmissionMemoV1(left,numbered,2**30)).toBe(true);}finally{JSON.parse=parse;}
  expect(parses).toBe(0);expect(await writeAdmissionMemoV1(right,objects,2**30)).toBe(true);
  expect(readFileSync(left).equals(readFileSync(right))).toBe(true);
  const oracle=python(left);expect(oracle.version).toBe(2);expect(oracle.observations).toBe(observations.length);
  expect(oracle.owners.map(owner=>owner.suffix)).toEqual(made.map(owner=>owner.suffix));
  oracle.owners.forEach((owner,at)=>expect(owner.rows).toEqual(made[at]!.rows.map(canonical)));
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("an owner row the capture did not retain is appended once, found again by its number, and the rows of two owners that name one row hand over one instance",()=>{
 const root=directory(),{pages,made,entries}=build(root,4,20,5);try{
  const kept=made[0]!.rows.slice(0,10),
   memo=packAdmissionMemoV1({format,scope,admission,observations:kept,owners:entries.map((entry,at)=>({suffix:made[at]!.suffix,facts:made[at]!.facts,rows:entry.rows,ids:pages.rowIds(entry)})),store:createPackedRowStoreV1()});
  const wrong=packAdmissionMemoV1({format,scope,admission,observations:kept,owners:entries.map((entry,at)=>({suffix:made[at]!.suffix,facts:made[at]!.facts,rows:entry.rows}))});
  expect(wrong.observations.length).toBe(new Set(made.flatMap(owner=>owner.rows).map(row=>JSON.stringify(row))).size);
  expect(wrong.observations.slice(0,10)).toEqual(kept);memo.owners.forEach((owner,at)=>expect(owner.rows.length).toBe(made[at]!.rows.length));
  const first=entries[0]!.rows as Row[],second=entries[1]!.rows as Row[],shared=made[0]!.rows.length-5;
  expect(first.slice(shared).map((row,at)=>row===second[second.length-5+at])).toEqual([true,true,true,true,true]);
  expect(first.slice(shared)).toEqual(made[0]!.rows.slice(shared));
 }finally{pages.close();rmSync(root,{recursive:true,force:true});}
});

test("a worker that restarts after a cut reads the persisted memo into a fresh process and publishes the same bytes, and a write cut in the middle leaves the persisted memo whole",async()=>{
 const root=directory();try{
  const first=build(root,60,80,12),path=join(root,scope+".admission.json");
  const pack=(built:ReturnType<typeof build>,observations:readonly unknown[])=>packAdmissionMemoV1({format,scope,admission,observations,owners:built.entries.map((entry,at)=>({suffix:built.made[at]!.suffix,get facts(){return built.pages.facts(entry);},rows:entry.rows,ids:built.pages.rowIds(entry)})),store:built.store});
  expect(await writeAdmissionMemoV1(path,pack(first,first.observations),2**30)).toBe(true);
  const persisted=readFileSync(path);first.pages.close();
  const stored=await readAdmissionMemoV1(path,scope,value=>value.format===format);expect(stored).toBeDefined();
  const store=createPackedRowStoreV1(),pages=createOwnerFactsPagesV1({residentCharacters:4000,maximumPageBytes:1<<30,directory:root,rows:store}),seeded:PagedOwnerEntryV1[]=[];
  for await(const owner of ownersOfAdmissionMemoV1(stored!)){const entry={suffix:owner.suffix,facts:owner.facts,rows:owner.rows};pages.admit(entry);seeded.push(entry);}
  expect(seeded.map(owner=>(owner as unknown as {suffix:string}).suffix)).toEqual(first.made.map(owner=>owner.suffix));seeded.forEach((owner,at)=>{expect(owner.rows).toEqual(first.made[at]!.rows);expect(pages.rowCount(owner)).toBe(first.made[at]!.rows.length);});
  const again=join(root,"again.admission.json"),memo=packAdmissionMemoV1({format,scope,admission:stored!.admission,observations:stored!.observations,owners:seeded.map(owner=>({suffix:(owner as unknown as {suffix:string}).suffix,get facts(){return pages.facts(owner);},rows:owner.rows,ids:pages.rowIds(owner)})),store});
  expect(await writeAdmissionMemoV1(again,memo,2**30)).toBe(true);expect(readFileSync(again).equals(persisted)).toBe(true);
  let reads=0;const cut={...memo,owners:memo.owners.map((owner,at)=>at<30?owner:{suffix:owner.suffix,rows:owner.rows,get facts():unknown{reads++;throw Error("cut");}})};
  await expect(writeAdmissionMemoV1(path,cut,2**30)).rejects.toThrow("cut");
  expect(reads).toBe(1);expect(readFileSync(path).equals(persisted)).toBe(true);expect(readdirSync(root).filter(name=>name.startsWith(scope+".admission.json."))).toEqual([]);
  pages.close();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("publication observes cancellation before it replaces the previous memo",async()=>{
 const root=directory(),database=new Database(":memory:");
 try{
  for(const vector of publicationSignalCases.vectors){
   const path=join(root,"publication.json"),controller=new AbortController(),cause=Error("publication cancelled"),observations:unknown[]=[];
   expect(await writeAdmissionMemoV1(path,{version:2,scope,format,admission,observations,owners:[{suffix:"committed",facts:{},rows:[]}]},1<<23)).toBe(true);
   const original=readFileSync(path);
   let visited=0;
   const memo={version:2 as const,scope,format,admission,observations,owners:Array.from({length:3},(_,at)=>({
    suffix:"new-"+at,rows:[],
    get facts(){visited++;if(at===vector.cancelOwner)controller.abort(cause);return "ä".repeat(1<<20);},
   }))};
   const pending=writeAdmissionMemoV1(path,memo,1<<23,controller.signal);
   if(vector.cancelOwner===null)expect(await pending).toBe(true);
   else{await expect(pending).rejects.toBe(cause);expect(readFileSync(path).equals(original)).toBe(true);}
   const persisted=readFileSync(path,"utf8");
   const decoded=database.query("select json_extract(value,'$.suffix') as name from json_each(?,'$.owners') order by key").all(persisted) as {name:string}[];
   expect(decoded.map(row=>row.name)).toEqual(vector.owners);
   expect(visited).toBe(vector.visited);
   expect(readdirSync(root)).toEqual(["publication.json"]);
  }
 }finally{database.close();rmSync(root,{recursive:true,force:true});}
});
