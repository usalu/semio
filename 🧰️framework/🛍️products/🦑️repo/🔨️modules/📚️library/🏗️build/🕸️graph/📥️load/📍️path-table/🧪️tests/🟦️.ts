/** 📍️ Contract: the path table of a memo is lossless: every row reads back as the row that was observed (same JSON text, so every digest, vouch and invalidation over the rows is unchanged), equal to an independent Python implementation, and a memo written with it is smaller and read back with the same observed digest.
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,mkdtempSync,readFileSync,readdirSync,rmSync,statSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{createPathRowDecoderV1,createPathTableBuilderV1}from"../🟦️.ts";
import{admissionMemoObservationDigestV1,packAdmissionMemoV1,readAdmissionMemoV1,writeAdmissionMemoV1}from"../../🧠️admission-memo/🟦️.ts";
import{forgetPersistedPathsV1,readForgottenPathsV1,rowsForgottenV1}from"../../🪦️forgotten-paths/🟦️.ts";
import rows from"./🔣️.json";

const encodeAll=(input:readonly unknown[])=>{const builder=createPathTableBuilderV1(),stored=input.map(row=>builder.encode(row));return{stored,table:builder.table()};};

test("every row of the vectors reads back as the same JSON text, and only plain absolute path rows are rewritten",()=>{
 const {stored,table}=encodeAll(rows),decode=createPathRowDecoderV1(JSON.parse(JSON.stringify(table)))!;
 expect(decode).toBeDefined();
 stored.forEach((item,at)=>{expect(JSON.stringify(decode(JSON.parse(JSON.stringify(item))))).toBe(JSON.stringify(rows[at]));});
 const rewritten=stored.filter(Array.isArray).length;
 expect(rewritten).toBeGreaterThan(10);expect(rewritten).toBeLessThan(rows.length);
 expect(stored[0]).toEqual(rows[0]);
 expect(Array.isArray(stored[10])).toBe(true);
 for(const at of [11,12,13,16,17,18])expect(stored[at]).toBe(rows[at]);
});

test("the table equals an independent Python implementation on the stored rows, the decoded rows and the table text",()=>{
 const run=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(rows),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const oracle=JSON.parse(run.stdout) as {table:string;stored:string;decoded:string},{stored,table}=encodeAll(rows);
 expect(JSON.stringify(table)).toBe(oracle.table);
 expect(JSON.parse(JSON.stringify(stored))).toEqual(JSON.parse(oracle.stored));
 expect(JSON.parse(oracle.decoded)).toEqual(JSON.parse(JSON.stringify(rows)));
});

test("a table that is not a tree and a stored row that names a missing directory are refused",()=>{
 expect(createPathRowDecoderV1([[0,"a"]])).toBeUndefined();expect(createPathRowDecoderV1([[-2,"a"]])).toBeUndefined();expect(createPathRowDecoderV1([["x","a"]])).toBeUndefined();expect(createPathRowDecoderV1("nope")).toBeUndefined();
 const decode=createPathRowDecoderV1([[-1,"a"]])!;
 expect(decode(["exists",0,"b",true])).toEqual({kind:"exists",path:"/a/b",fact:true});
 expect(decode(["exists",1,"b",true])).toBeUndefined();expect(decode(["exists",0,5,true])).toBeUndefined();expect(decode(["exists",0,"b"])).toBeUndefined();
 expect(createPathRowDecoderV1(undefined)!(["exists",0,"b",true])).toBeUndefined();
});

const memoOf=(input:readonly unknown[])=>packAdmissionMemoV1({format:"a".repeat(64),scope:"s".repeat(8),admission:{owners:[],files:[],targets:{},inputs:{},catalogProviders:[]} as never,observations:input,owners:[{suffix:"o\0[[],[]]",facts:{project:{name:"o"}},rows:input.slice(0,10)}]});

test("a memo of these rows is written smaller, read back row for row with the same observed digest as the plain rows",async()=>{
 const root=mkdtempSync(join(tmpdir(),"path-table-"));
 try{
  const normal=rows.filter(row=>Object.keys(row).join()==='kind,path,fact'),input=Array.from({length:300},(_,at)=>normal[at%normal.length]!).map((row,at)=>row.kind==="exists"&&typeof row.path==="string"&&row.path.startsWith("/")&&!row.path.endsWith("/")&&!row.path.includes("//")?{...row,path:row.path+"-"+at}:row),memo=memoOf(input),path=join(root,"m.admission.json");
  expect(await writeAdmissionMemoV1(path,memo,1<<30)).toBe(true);
  expect(statSync(path).size).toBeLessThan(JSON.stringify(memo).length);
  const stored=await readAdmissionMemoV1(path,"s".repeat(8),()=>true);expect(stored).toBeDefined();
  expect(stored!.observedDigest).toBe(admissionMemoObservationDigestV1(memo));
  const back=Array.from({length:stored!.observations.length},(_,at)=>stored!.observations.freshAt(at));
  expect(back.map(row=>JSON.stringify(row))).toEqual(input.map(row=>JSON.stringify(row)));
  await stored!.close();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a memo whose directory table is damaged is a miss, not a wrong plan",async()=>{
 const root=mkdtempSync(join(tmpdir(),"path-table-"));
 try{
  const path=join(root,"m.admission.json"),memo=memoOf(rows);expect(await writeAdmissionMemoV1(path,memo,1<<30)).toBe(true);
  const text=readFileSync(path,"utf8"),damaged=text.replace(/"inventory":\[\[-1,"Users"\]/u,'"inventory":[[7,"Users"]');expect(damaged).not.toBe(text);
  await Bun.write(path,damaged);
  expect(await readAdmissionMemoV1(path,"s".repeat(8),()=>true)).toBeUndefined();
  expect(readdirSync(root)).toEqual(["m.admission.json"]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("invalidation by path fires on the decoded rows exactly as on the observed rows (every forgotten path, every row)",async()=>{
 const root=mkdtempSync(join(tmpdir(),"path-table-"));
 try{
  const file=join(root,"f.forgotten.json"),{stored,table}=encodeAll(rows),decode=createPathRowDecoderV1(JSON.parse(JSON.stringify(table)))!,back=stored.map(item=>decode(JSON.parse(JSON.stringify(item)))!);
  const candidates=[...new Set(rows.flatMap(row=>typeof row.path==="string"&&row.path.startsWith("/")?[row.path,row.path.slice(0,row.path.lastIndexOf("/"))||"/"]:[]))];
  let fired=0;
  for(const forgotten of candidates){
   rmSync(file,{force:true});await forgetPersistedPathsV1(file,[forgotten],Date.now()+1000);
   const set=readForgottenPathsV1(file,Date.now());
   for(let at=0;at<rows.length;at++){
    const left=rowsForgottenV1(set,[rows[at]],0),right=rowsForgottenV1(set,[back[at]!],0);
    expect(right).toBe(left);if(left)fired++;
   }
   const whole=rowsForgottenV1(set,rows,0),wholeBack=rowsForgottenV1(set,back,0);expect(wholeBack).toBe(whole);
  }
  expect(fired).toBeGreaterThan(5);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a recorded real memo reads back with the same observed digest and the same rows, and is smaller on disk",async()=>{
 const directory=join(process.env.SEMIO_MACHINE_STATE_DIRECTORY??"","b","g","m","selected");
 if(!existsSync(directory)){return;}
 const candidates=readdirSync(directory).filter(name=>name.endsWith(".admission.json")).map(name=>({name,size:statSync(join(directory,name)).size})).filter(item=>item.size>2e6&&item.size<4e7).sort((a,b)=>a.size-b.size);
 if(candidates.length===0)return;
 const source=join(directory,candidates[0]!.name),scope=candidates[0]!.name.slice(0,-".admission.json".length),root=mkdtempSync(join(tmpdir(),"path-table-"));
 try{
  const first=await readAdmissionMemoV1(source,scope,()=>true);
  if(first===undefined)return;
  const rowsOf=(memo:NonNullable<typeof first>)=>Array.from({length:memo.observations.length},(_,at)=>memo.observations.freshAt(at));
  const original=rowsOf(first),digest=first.observedDigest,admission=first.admission,format=first.format;
  const owners=[] as {suffix:string;facts:unknown;rows:readonly unknown[]}[];
  for await(const owner of first.owners as AsyncIterable<{suffix:string;facts:unknown;rows:number[]}>)owners.push({suffix:owner.suffix,facts:owner.facts,rows:owner.rows.map(at=>original[at])});
  const memo=packAdmissionMemoV1({format,scope,admission,observations:original,owners}),target=join(root,"copy.admission.json");
  expect(await writeAdmissionMemoV1(target,memo,2**31)).toBe(true);
  const second=await readAdmissionMemoV1(target,scope,()=>true);expect(second).toBeDefined();
  expect(second!.observedDigest).toBe(digest);
  expect(rowsOf(second!).map(row=>JSON.stringify(row))).toEqual(original.map(row=>JSON.stringify(row)));
  const ids:string[]=[];for await(const owner of second!.owners as AsyncIterable<{suffix:string;rows:number[]}>)ids.push(owner.suffix+":"+owner.rows.join(","));
  expect(ids).toEqual(owners.map(owner=>owner.suffix+":"+memo.owners.find(each=>each.suffix===owner.suffix)!.rows.join(",")));
  expect(statSync(target).size).toBeLessThan(statSync(source).size);
  await second!.close();
 }finally{rmSync(root,{recursive:true,force:true});}
});
