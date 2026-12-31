import { Database } from "bun:sqlite";
import graphVectors from "./bim-materialized-runtime-vectors.json";
import { collectMaterializationClosureV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🔗️dependencies/📦️materialize/🟦️.ts";
import { expect,test } from "bun:test";
import { mkdir,mkdtemp,readFile,realpath,rm,symlink,writeFile } from "node:fs/promises";
import { join } from "node:path";
import { withCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { inspectMaterializationTreeV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🔗️dependencies/📦️materialize/🟦️.ts";
import { withBimMaterializedRuntimeV1 } from "./bim-materialized-runtime.ts";

test("materializes leased provider closure into the authenticated candidate and refuses drift",async()=>{
 const base=await mkdtemp(join(import.meta.dirname,"🗑️generated","mr-")),workspace=join(base,"w"),store=join(base,"store"),a="a".repeat(64),b="b".repeat(64);
 const one=join(store,a.slice(0,20)),two=join(store,b.slice(0,20)),node=join(one,"node_modules"),signal=new AbortController().signal;
 try{
  await mkdir(join(workspace,"packages","local"),{recursive:true});await writeFile(join(workspace,"packages","local","index.js"),"candidate");
  await mkdir(node,{recursive:true});await mkdir(join(two,"node_modules","remote"),{recursive:true});
  await writeFile(join(two,"node_modules","remote","index.js"),"remote");
  await symlink(join(workspace,"packages","local"),join(node,"local"),process.platform==="win32"?"junction":"dir");
  await symlink(join(two,"node_modules","remote"),join(node,"remote"),process.platform==="win32"?"junction":"dir");
  await symlink(node,join(workspace,"node_modules"),process.platform==="win32"?"junction":"dir");
  const owner=(root:string,generation:string)=>({root,generation,verify:async()=>{const observed=await inspectMaterializationTreeV1(root,100,()=>signal.throwIfAborted());return {entries:observed.rows.length+1,files:observed.files,sha256:observed.digest};}});
  const owners=new Map([[a.slice(0,20),owner(one,a)],[b.slice(0,20),owner(two,b)]]);
  const providers={root:store,maximum:5,acquire:async(prefix:string)=>{const found=owners.get(prefix);if(!found)throw Error("missing provider");return found;}};
  const bindings=new Map([[join(workspace,"node_modules"),node]]),generations=new Map([[one,owners.get(a.slice(0,20))!]]);
  const report={version:1 as const,sha256:"c".repeat(64),scopes:[{scope:".",generation:a,receiptFingerprint:"ready",bindings:[{sourceDirectory:join(workspace,"node_modules"),targetDirectory:node}]}]};
  await withCheckoutSnapshotV1({workspace,state:join(base,"state"),entries:["packages","node_modules"],settle:false,omitGeneratedOutputs:true,environment:{...process.env,SEMIO_LAND_CACHE:base}},async held=>{
   const request={workspace,source:held.root,digest:held.digest,output:join(base,"copy"),signal,bindings,generations,providers,planned:report,recheckPlanned:async()=>report};
   let active=false;const scope=async(body:any)=>{active=true;try{return await body(request);}finally{active=false;}};
   await withBimMaterializedRuntimeV1(scope,async runtime=>{
    expect(active).toBe(true);expect(runtime.receipt.generations).toHaveLength(2);
    const copied=runtime.relocations.get(one)!;
    expect(await realpath(join(copied,"node_modules","local"))).toBe(await realpath(join(held.root,"packages","local")));
    expect(await readFile(join(copied,"node_modules","remote","index.js"),"utf8")).toBe("remote");
   });
   expect(active).toBe(false);await rm(request.output,{recursive:true});
   await expect(withBimMaterializedRuntimeV1(scope,async runtime=>{await writeFile(join(runtime.relocations.get(two)!,"node_modules","remote","index.js"),"altered");})).rejects.toThrow("changed");
   await rm(request.output,{recursive:true});
   await expect(withBimMaterializedRuntimeV1(scope,async()=>{await writeFile(join(two,"node_modules","remote","index.js"),"changed");})).rejects.toThrow("provider content changed");
   await writeFile(join(two,"node_modules","remote","index.js"),"remote");await rm(request.output,{recursive:true});
   const wrongPlan={...report,scopes:[{...report.scopes[0]!,generation:b}]};
   const wrongScope=async(body:any)=>body({...request,planned:wrongPlan,recheckPlanned:async()=>wrongPlan});
   await expect(withBimMaterializedRuntimeV1(wrongScope,async()=>{})).rejects.toThrow("Planned generation differs");
   const foreign=join(base,"foreign");await mkdir(foreign);await rm(join(node,"local"));await symlink(foreign,join(node,"local"),process.platform==="win32"?"junction":"dir");
   await expect(withBimMaterializedRuntimeV1(scope,async()=>{})).rejects.toThrow("outside owned roots");
  });
 }finally{await rm(base,{recursive:true,force:true});}
},30000);

test("provider closure agrees with recursive SQLite reachability",async()=>{
 using db=new Database(":memory:");
 db.run("CREATE TABLE edge(source TEXT, target TEXT)");
 db.run("CREATE TABLE seed(id TEXT)");
 for(const row of graphVectors){
  db.run("DELETE FROM edge");db.run("DELETE FROM seed");
  for(const [a,b] of row.edges)db.run("INSERT INTO edge VALUES (?,?)",[a,b]);
  for(const seed of row.seeds)db.run("INSERT INTO seed VALUES (?)",[seed]);
  const expected=db.query("WITH RECURSIVE reach(id) AS (SELECT id FROM seed UNION SELECT edge.target FROM edge JOIN reach ON edge.source=reach.id) SELECT id FROM reach ORDER BY id").all().map((x:any)=>x.id);
  const encode=(id:string)=>id.repeat(20);
  const actual=await collectMaterializationClosureV1(row.seeds.map(encode),10,async id=>row.edges.filter(edge=>encode(edge[0]!)===id).map(edge=>encode(edge[1]!)));
  expect(expected).toEqual(row.expected);expect(actual).toEqual(expected.map(encode));
 }
});
