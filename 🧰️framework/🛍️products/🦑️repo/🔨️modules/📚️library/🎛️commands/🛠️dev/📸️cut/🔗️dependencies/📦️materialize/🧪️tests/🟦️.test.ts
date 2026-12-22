import {describe,expect,it} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json" with {type:"json"};
import {materializationDigestV1} from "../🟦️.ts";

describe("dependency materialization records",()=>{
 it("matches an independent SQLite and WebCrypto projection",async()=>{
  const db=new Database(":memory:");db.run("create table rows(path text,kind text,value text,size integer,mode integer)");
  const insert=db.prepare("insert into rows values(?,?,?,?,?)");for(const row of fixture.valid)insert.run(...row as [string,string,string,number,number]);
  const rows=db.query("select path,kind,value,size,mode from rows order by path collate binary").values();
  const text=rows.map(row=>JSON.stringify(row)+"\n").join("");
  const digest=Buffer.from(await crypto.subtle.digest("SHA-256",new TextEncoder().encode(text))).toString("hex");
  expect(materializationDigestV1(fixture.valid as never)).toBe(digest);db.close();
 });
 for(const row of fixture.invalid)it("refuses an invalid or noncanonical row sequence",()=>expect(()=>materializationDigestV1(row as never)).toThrow());
});

it("holds and copies complete generations with internal, cross-generation and workspace links",async()=>{
 const {mkdir,mkdtemp,writeFile,symlink,realpath,rm,chmod}=await import("node:fs/promises"),{tmpdir}=await import("node:os"),{join}=await import("node:path");
 const base=await mkdtemp(join(tmpdir(),"dependency-copy-"));
 try{
  const live=join(base,"live"),overlay=join(base,"out","w"),genbase=join(live,".cache","j"),ga="a".repeat(64),gb="b".repeat(64),a=join(genbase,ga.slice(0,20)),b=join(genbase,gb.slice(0,20));
  for(const path of [join(a,"local"),join(b,"other"),join(live,"project"),join(overlay,"project")])await mkdir(path,{recursive:true});
  await writeFile(join(a,"local","a"),"alpha");await chmod(join(a,"local","a"),0o755);await writeFile(join(b,"other","b"),"beta");await writeFile(join(live,"project","index"),"owned");await writeFile(join(overlay,"project","index"),"owned");
  for(const [target,path] of [[join(b,"other"),join(a,"cross")],[join(live,"project"),join(a,"workspace")],[join(a,"local"),join(a,"internal")],[join(live,"project"),join(a,"local","workspace")]])await symlink(target,path,"junction");if(process.platform!=="win32")await chmod(join(a,"local"),0o555);
  const owner=await import("../🟦️.ts"),make=(root:string,generation:string)=>({generation,verify:async()=>{const row=await owner.inspectMaterializationTreeV1(root,100,()=>{});return {entries:row.rows.length+1,files:row.files,sha256:row.digest};}});
  const sources=await owner.inspectMaterializationSourcesV1(new Map([[a,make(a,ga)],[b,make(b,gb)]]),()=>{}),result=await owner.materializeDependencySourcesV1(sources,live,overlay,join(base,"out","d"),()=>{}),receipt={version:1 as const,generations:result.generations},ca=result.relocations.get(a)!,cb=result.relocations.get(b)!;
  await owner.verifyMaterializationReceiptV1(receipt,join(base,"out","d"),()=>{});
  expect(await realpath(join(ca,"cross"))).toBe(await realpath(join(cb,"other")));expect(await realpath(join(ca,"workspace"))).toBe(await realpath(join(overlay,"project")));expect(await realpath(join(ca,"internal"))).toBe(await realpath(join(ca,"local")));expect(await realpath(join(ca,"local","workspace"))).toBe(await realpath(join(overlay,"project")));
  const rows=await owner.inspectMaterializationTreeV1(ca,100,()=>{}),db=new Database(":memory:");db.run("create table rows(path text,kind text,value text,size integer,mode integer)");const insert=db.prepare("insert into rows values(?,?,?,?,?)");for(const row of rows.rows)insert.run(...row);
  const text=db.query("select path,kind,value,size,mode from rows order by path collate binary").values().map(row=>JSON.stringify(row)+"\n").join(""),oracle=Buffer.from(await crypto.subtle.digest("SHA-256",new TextEncoder().encode(text))).toString("hex");expect(rows.digest).toBe(oracle);db.close();
  if(process.platform!=="win32"){await chmod(join(ca,"local","a"),0o644);await expect(owner.verifyMaterializationReceiptV1(receipt,join(base,"out","d"),()=>{})).rejects.toThrow();await chmod(join(ca,"local","a"),0o755);}
  await writeFile(join(ca,"local","a"),"changed");await expect(owner.verifyMaterializationReceiptV1(receipt,join(base,"out","d"),()=>{})).rejects.toThrow();
 }finally{await chmod(join(base,"live",".cache","j","a".repeat(20),"local"),0o755).catch(()=>{});await chmod(join(base,"out","d","a".repeat(20),"local"),0o755).catch(()=>{});await rm(base,{recursive:true,force:true});}
});

it("groups only equal file content, size and mode for cloned allocation",async()=>{
 const {collectMaterializationFileSizesV1}=await import("../🟦️.ts"),rows=[
  ["a","file","a".repeat(64),7,420],["b","file","a".repeat(64),7,420],["c","file","a".repeat(64),7,493],["d","file","b".repeat(64),9,420],["e","directory","",0,493],
 ] as const,actual=new Map<string,number>();collectMaterializationFileSizesV1(rows,actual);
 const db=new Database(":memory:");db.run("create table files(digest text,size integer,mode integer)");const add=db.prepare("insert into files values(?,?,?)");for(const row of rows)if(row[1]==="file")add.run(row[2],row[3],row[4]);
 const expected=db.query("select distinct digest,size,mode from files").values();expect(actual.size).toBe(expected.length);expect([...actual.values()].reduce((a,b)=>a+b,0)).toBe(expected.reduce((sum,row)=>sum+Number(row[1]),0));db.close();
});

it("retains the captured endpoints and their complete provider closure",async()=>{
 const {collectMaterializationClosureV1}=await import("../🟦️.ts"),fixture=(await import("./scope.json",{with:{type:"json"}})).default,known=new Set(fixture.known),seeds=fixture.endpoints.filter(row=>row.captured).map(row=>row.generation);
 const read=async(id:string)=>{if(!known.has(id))throw Error("unowned provider");return fixture.providers.filter(row=>row.from===id).map(row=>row.to);},actual=await collectMaterializationClosureV1(seeds,known.size,read);
 const db=new Database(":memory:");db.run("create table edge(parent text,child text)");db.run("create table seed(id text)");for(const row of fixture.providers)db.run("insert into edge values(?,?)",[row.from,row.to]);for(const id of seeds)db.run("insert into seed values(?)",[id]);const independent=db.query("with recursive reach(id) as (select id from seed union select edge.child from edge join reach on edge.parent=reach.id) select id from reach order by id").values().map(row=>row[0]);expect(actual).toEqual(fixture.expected);expect(actual).toEqual(independent);db.close();
 await expect(collectMaterializationClosureV1(seeds,2,read)).rejects.toThrow();await expect(collectMaterializationClosureV1(seeds,known.size,async id=>id==="2".repeat(20)?["7".repeat(20)]:read(id))).rejects.toThrow();
});

it("selects only captured endpoints and refuses an unowned required provider",async()=>{
 const {mkdir,mkdtemp,writeFile,symlink,rm}=await import("node:fs/promises"),{tmpdir}=await import("node:os"),{join,basename}=await import("node:path"),owner=await import("../🟦️.ts"),base=await mkdtemp(join(tmpdir(),"dependency-scope-"));
 try{
  const live=join(base,"live"),cut=join(base,"cut"),store=join(live,".cache","j"),ids=["1","2","3","9"].map(value=>value.repeat(20)),roots=new Map(ids.map(id=>[id,join(store,id)]));
  for(const path of [join(live,"plugin"),join(live,"teaching"),join(live,"shared"),join(live,"missing"),join(cut,"plugin"),join(cut,"shared"),...ids.map(id=>join(roots.get(id)!,"node_modules"))])await mkdir(path,{recursive:true});
  await writeFile(join(roots.get(ids[2]!)!,"node_modules","owned"),"provider");
  for(const id of ids.slice(0,2))await symlink(join(roots.get(ids[2]!)!,"node_modules"),join(roots.get(id)!,"node_modules","provider"),"junction");
  await symlink(join(live,"shared"),join(roots.get(ids[0]!)!,"node_modules","workspace"),"junction");await symlink(join(live,"missing"),join(roots.get(ids[3]!)!,"node_modules","unrelated"),"junction");
  const bindings=new Map([[join(live,"node_modules"),join(roots.get(ids[0]!)!,"node_modules")],[join(live,"plugin","node_modules"),join(roots.get(ids[1]!)!,"node_modules")],[join(live,"teaching","node_modules"),join(roots.get(ids[3]!)!,"node_modules")]]),known=new Set(ids);
  const providers={root:store,maximum:4,acquire:async(id:string)=>{if(!known.has(id))throw Error("unowned");const root=roots.get(id)!;return {root,generation:id+"0".repeat(44),verify:async()=>{const row=await owner.inspectMaterializationTreeV1(root,100,()=>{});return {entries:row.rows.length+1,files:row.files,sha256:row.digest};}};}};
  const selected=await owner.selectMaterializationSourcesV1(bindings,live,cut,providers,()=>{}),found=[...selected.keys()].map(path=>basename(path)).sort(),db=new Database(":memory:");
  db.run("create table edge(parent text,child text)");db.run("create table seed(id text)");for(const id of ids.slice(0,2)){db.run("insert into edge values(?,?)",[id,ids[2]!]);db.run("insert into seed values(?)",[id]);}
  const expected=db.query("with recursive reach(id) as (select id from seed union select edge.child from edge join reach on edge.parent=reach.id) select id from reach order by id").values().map(row=>row[0]);expect(found).toEqual(expected);db.close();
  known.delete(ids[2]!);await expect(owner.selectMaterializationSourcesV1(bindings,live,cut,providers,()=>{})).rejects.toThrow("unowned");known.add(ids[2]!);
  await symlink(join(live,"missing"),join(roots.get(ids[0]!)!,"node_modules","required"),"junction");await expect(owner.selectMaterializationSourcesV1(bindings,live,cut,providers,()=>{})).rejects.toThrow("workspace target missing");
 }finally{await rm(base,{recursive:true,force:true});}
});
