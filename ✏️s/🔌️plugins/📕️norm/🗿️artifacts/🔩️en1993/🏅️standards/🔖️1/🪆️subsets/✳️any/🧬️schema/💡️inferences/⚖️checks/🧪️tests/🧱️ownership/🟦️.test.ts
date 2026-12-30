import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import Ajv from"ajv";
import{readFile}from"node:fs/promises";
import{resolve,join}from"node:path";
import{readRustSourceClosureV1}from"@semio-tech/process/artifacts/native-build/source";
import fixture from"./🔣️.json"with{type:"json"};

test("EN 1993 check owners have disjoint bounded release source closures",async()=>{
 const valid=new Ajv().compile({type:"object",additionalProperties:false,required:["maximumBytes","maximumLines","maximumFiles","owners"],properties:{maximumBytes:{type:"integer",minimum:1},maximumLines:{type:"integer",minimum:1},maximumFiles:{type:"integer",minimum:1},owners:{type:"array",minItems:3,uniqueItems:true,items:{type:"string"}}}});expect(valid(fixture)).toBe(true);
 const workspace=process.cwd(),checks=resolve(import.meta.dir,"../.."),db=new Database(":memory:");db.exec("create table sources(owner text,path text primary key,bytes integer,lines integer)");
 try{for(const owner of fixture.owners){const base=join(checks,owner),rows=await readRustSourceClosureV1([join(base,"🦀️.rs")],workspace,["target_arch=wasm32","target_os=wasi","target_env=p2","target_family=wasm","target_pointer_width=32"],async path=>readFile(path).catch(e=>{if((e as NodeJS.ErrnoException).code==="ENOENT")return null;throw e;}),{manifestDirectory:join(base,"📦️packages/🦀️rust"),generated:()=>undefined});for(const row of rows.filter(row=>row.kind==="source"))db.query("insert into sources values (?1,?2,?3,?4)").run(owner,row.path,row.bytes,row.activeLines);}
  for(const owner of fixture.owners){const row=db.query<{files:number;bytes:number;lines:number},[string]>("select count(*) files,coalesce(sum(bytes),0) bytes,coalesce(sum(lines),0) lines from sources where owner=?1").get(owner)!;expect(row.files,owner).toBeGreaterThan(0);expect(row.files,owner).toBeLessThanOrEqual(fixture.maximumFiles);expect(row.bytes,owner).toBeLessThanOrEqual(fixture.maximumBytes);expect(row.lines,owner).toBeLessThanOrEqual(fixture.maximumLines);}
 }finally{db.close();}
});
