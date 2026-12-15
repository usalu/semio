import {expect,spyOn,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import Ajv from "ajv";
import ts from "typescript";
import type {FleetManifestEntryV1} from "../../../📒️journal/🟦️.ts";
import {INDEX_BASE_V1,INDEX_PREFIX_V1,indexRealmV1,type IndexHostV1} from "../../../🌿️git/🟦️.ts";
import {ReplicaQueueV1} from "../../🟦️.ts";
import {CompactTableV1,ReplicaBookV1} from "../🟦️.ts";
import witness from "./🔣️.json" with {type:"json"};
import schema from "./🧬️.json" with {type:"json"};
import holdersWitness from "./🧫️fixtures/🫗️holders.json" with {type:"json"};
import belowWitness from "./🧫️fixtures/🪜️below.json" with {type:"json"};
import {testPythonV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";

const source=ts.createSourceFile("replica.ts",readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),host=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="indexHost"),plain=source.statements.find(node=>ts.isVariableStatement(node)&&node.declarationList.declarations.some(value=>value.name.getText(source)==="plain"));
const code=ts.transpileModule(host!.getText(source)+"\n"+plain!.getText(source).replace(/^export\s+/u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
const buildHost=Function("indexHosts","INDEX_BASE_V1","INDEX_PREFIX_V1","indexRealmV1",code+";return indexHost")(new WeakMap(),INDEX_BASE_V1,INDEX_PREFIX_V1,indexRealmV1) as (input:{book:ReplicaBookV1;manifest:CompactTableV1;files:CompactTableV1;queue:ReplicaQueueV1;settings:{worktree:string;originId:string;groupId:string;now:()=>number}})=>IndexHostV1;
const hlc="1700000000000-000000-g1-server";
function entry(operation:"link"|"delete"|"put"):FleetManifestEntryV1{
 if(operation==="link")return {operation,hlc,target:"100644 "+"a".repeat(40)};
 if(operation==="delete")return {operation,hlc};
 return {operation,hlc,sha256:"b".repeat(64),bytes:1,executable:false};
}

test("stage register projections decode only the exact live sparse registers in ID order",()=>{
 expect(new Ajv({strict:true}).validate(schema,witness)).toBe(true);
 const database=new Database(":memory:");
 try{
  const oracle=database.query(`with typed as (
   select key as id,json_extract(value,'$.path') as path,json_extract(value,'$.manifest') as manifest,json_extract(value,'$.held') as held,json_extract(value,'$.queue') as queue from json_each(?1)
  ), registers as (select * from typed where path=?2 or substr(path,1,length(?3))=?3)
  select 'each' as view,id,path,manifest as operation from registers where path<>?2 and manifest is not null
  union all select 'held',id,path,held from registers where held is not null
  union all select 'pending',id,path,manifest from registers where queue='pending'
  order by view,id`).all(JSON.stringify(witness.rows),INDEX_BASE_V1,INDEX_PREFIX_V1) as {view:string;path:string;operation:string}[];
  const original=new ReplicaBookV1();
  for(const row of witness.rows){const id=original.intern(row.path);expect(original.intern(row.path)).toBe(id);}
  for(let i=0;i<witness.ordinaryRows;i++)original.intern("file-"+i+".ts");
  const columns=original.columns(),checkpoint=new ReplicaBookV1();
  checkpoint.intern(".cache/f/index/replaced");
  checkpoint.adopt({...columns,starts:columns.starts.slice(),lengths:columns.lengths.slice(),hashes:columns.hashes.slice(),folded:columns.folded.slice(),pages:columns.pages.map(page=>Buffer.from(page))},original.count,original.origins);
  for(const book of [original,checkpoint]){
   const later=book.intern(".cache/f/index/later");
   const manifest=new CompactTableV1(book,false),files=new CompactTableV1(book,true),queue=new ReplicaQueueV1(book,manifest);
   for(const row of witness.rows){
    const id=book.find(row.path)!;
    if(row.manifest!==null)manifest.write(id,entry(row.manifest as "link"|"delete"|"put"));
    if(row.held!==null)files.write(id,entry(row.held as "link"|"delete"|"put"));
    if(row.queue==="pending")queue.addId(id);else if(row.queue==="parked")queue.parkId(id);
   }
   for(let i=0;i<witness.ordinaryRows;i++){
    const id=book.find("file-"+i+".ts")!,row=entry("put");
    manifest.write(id,row);files.write(id,row);queue.addId(id);
   }
   manifest.write(later,entry("link"));manifest.clearId(later);
   const views=buildHost({book,manifest,files,queue,settings:{worktree:"/fixture",originId:"g1-server",groupId:"g1",now:()=>0}}),base=views.base(),observed:{view:string;path:string;operation:string}[]=[];
   expect(base?.operation).toBe("link");
   const reads=spyOn(book,"name");
   try{
    views.each((path,row)=>observed.push({view:"each",path,operation:row.operation}));
    views.held((path,row)=>observed.push({view:"held",path,operation:row.operation}));
    for(const [path,row] of views.pending())observed.push({view:"pending",path,operation:row.operation});
    expect(observed).toEqual(oracle.map(({view,path,operation})=>({view,path,operation})));
    expect(reads.mock.calls.length).toBe(oracle.length);
   }finally{reads.mockRestore();}
  }
 }finally{database.close();}
});

const python=testPythonV1(),oracleLines=python===null?null:Bun.spawnSync([python,join(import.meta.dirname,"🐍️.py"),join(import.meta.dirname,"🧫️fixtures","🫗️holders.json"),join(import.meta.dirname,"🧫️fixtures","🪜️below.json")]).stdout.toString().trim().split("\n");

test("holdersOf finds the lowest admitted live put of every wanted hash in one pass, alike with SQLite and the Python oracle, and allocates no buffer or name per row",()=>{
 const book=new ReplicaBookV1(),manifest=new CompactTableV1(book,false),admitted=new Set<number>();
 for(const row of holdersWitness.rows){
  const id=book.intern(row.path);
  manifest.write(id,row.operation==="put"?{hlc,operation:"put",sha256:row.sha!,bytes:1,executable:"executable" in row}:row.operation==="link"?{hlc,operation:"link",target:"t"}:{hlc,operation:"delete"});
  if(row.accept)admitted.add(id);
 }
 const database=new Database(":memory:");
 try{
  const sqlite=database.query(`with rows as (select key as id,json_extract(value,'$.path') as path,json_extract(value,'$.operation') as operation,json_extract(value,'$.sha') as sha,json_extract(value,'$.accept') as accept from json_each(?1)),
   wants as (select value as want,min(key) as first from json_each(?2) where length(value)=64 and lower(value) not glob '*[^0-9a-f]*' group by value)
   select want,(select path from rows where operation='put' and accept=1 and sha=lower(want) order by id limit 1) as holder from wants order by first`).all(JSON.stringify(holdersWitness.rows),JSON.stringify(holdersWitness.wants)) as {want:string;holder:string|null}[];
  const allocations=[spyOn(Buffer,"from"),spyOn(book,"name"),spyOn(manifest,"ids")];
  let found:Map<string,number>;
  try{found=manifest.holdersOf(holdersWitness.wants,id=>admitted.has(id));for(const spy of allocations)expect(spy).not.toHaveBeenCalled();}
  finally{for(const spy of allocations)spy.mockRestore();}
  const ours=sqlite.map(({want})=>({want,holder:found.has(want)?book.name(found.get(want)!):null}));
  expect(ours).toEqual(sqlite);
  expect(found.size).toBe(sqlite.filter(row=>row.holder!==null).length);
  if(oracleLines!==null)expect(oracleLines.filter(line=>line.startsWith("holder:"))).toEqual(sqlite.map(row=>`holder:${row.want}:${row.holder??"none"}`));
  for(const row of holdersWitness.rows)if(row.sha!==null){const id=book.find(row.path)!;expect([manifest.shaIs(id,row.sha),manifest.shaIs(id,row.sha.toUpperCase()),manifest.shaIs(id,"0".repeat(64)),manifest.shaIs(id,"x")]).toEqual([true,true,row.sha==="0".repeat(64),false]);}
 }finally{database.close();}
});

test("below matches every directory above a path, or only its parent, on the stored bytes, alike with the string definition, SQLite and the Python oracle, and decodes no name",()=>{
 const book=new ReplicaBookV1(),ids=belowWitness.paths.map(path=>book.intern(path)),database=new Database(":memory:"),reference=(path:string,prefixes:ReadonlySet<string>,parent:boolean):boolean=>{
  if(parent){const cut=path.lastIndexOf("/");return prefixes.has(cut<0?"":path.slice(0,cut));}
  for(let cut=path.lastIndexOf("/");cut>0;cut=path.lastIndexOf("/",cut-1))if(prefixes.has(path.slice(0,cut)))return true;
  return false;
 };
 try{
  belowWitness.cases.forEach((item,index)=>{
   const prepared=book.prefixes(item.prefixes),names=spyOn(book,"name");
   let ours:boolean[];
   try{ours=ids.map(id=>book.below(id,prepared,item.parent));expect(names).not.toHaveBeenCalled();}finally{names.mockRestore();}
   const expected=belowWitness.paths.map(path=>reference(path,new Set(item.prefixes),item.parent));
   const sqlite=belowWitness.paths.map(path=>(database.query(`select exists(select 1 from json_each(?2) where (?3=0 and value<>'' and substr(?1,1,length(value)+1)=value||'/' and length(?1)>length(value)+1) or (?3=1 and ((value='' and (instr(?1,'/')=0 or instr(?1,'/')=1 and instr(substr(?1,2),'/')=0)) or (value<>'' and substr(?1,1,length(value)+1)=value||'/' and instr(substr(?1,length(value)+2),'/')=0)))) as hit`).get(path,JSON.stringify(item.prefixes.filter(prefix=>prefix.isWellFormed())),item.parent?1:0) as {hit:number}).hit===1);
   expect([index,ours]).toEqual([index,expected]);
   expect([index,sqlite]).toEqual([index,expected]);
   if(oracleLines!==null)expect(belowWitness.paths.map(path=>oracleLines.includes(`below:${index}:${path}:${reference(path,new Set(item.prefixes),item.parent)}`))).toEqual(belowWitness.paths.map(()=>true));
  });
 }finally{database.close();}
});

test("a fleet-sized want list over a large table is answered in one pass that admits only exact matches",()=>{
 const book=new ReplicaBookV1(),manifest=new CompactTableV1(book,false),rows=50_000,sha=(index:number):string=>index.toString(16).padStart(64,"0");
 for(let index=0;index<rows;index++)manifest.write(book.intern(`tree/${index}.txt`),{hlc,operation:"put",sha256:sha(index),bytes:1,executable:false});
 const wants=[...Array.from({length:64*16},(_,index)=>sha(rows+index)),sha(rows-1),sha(0)],visited:number[]=[],names=spyOn(book,"name");
 let found:Map<string,number>;
 try{found=manifest.holdersOf(wants,id=>{visited.push(id);return true;});expect(names).not.toHaveBeenCalled();}finally{names.mockRestore();}
 expect([found.size,found.get(sha(rows-1)),found.get(sha(0))]).toEqual([2,book.find(`tree/${rows-1}.txt`),book.find("tree/0.txt")]);
 expect(visited.sort((left,right)=>left-right)).toEqual([book.find("tree/0.txt")!,book.find(`tree/${rows-1}.txt`)!]);
},60_000);

test("a local row carries the verified bit and a row without it reads unverified, the shared table never does",()=>{
 const book=new ReplicaBookV1(),files=new CompactTableV1(book,true),shared=new CompactTableV1(book,false);
 const entry=(index:number)=>({hlc:`${1_700_000_000_000+index}-000001-o1`,operation:"put" as const,sha256:"11".repeat(32),bytes:3,executable:false,mtimeMs:5.5,seenMs:9000});
 files.set("v.txt",entry(1));files.set("u.txt",{...entry(2),unverified:true as const});shared.set("s.txt",entry(3));
 expect([files.get("v.txt")!.unverified,files.get("u.txt")!.unverified,shared.get("s.txt")!.unverified]).toEqual([undefined,true,undefined]);
 files.columns(book.count).flags[book.find("v.txt")!]&=~32;
 expect(files.get("v.txt")!.unverified).toBe(true);
});
