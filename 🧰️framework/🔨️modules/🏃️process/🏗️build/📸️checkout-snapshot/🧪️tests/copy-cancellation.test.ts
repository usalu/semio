import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {existsSync,readdirSync} from "node:fs";
import {mkdir,mkdtemp,readdir,rm,writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {captureCheckoutSnapshotV1,checkoutSnapshotBaseV1} from "../🟦️.ts";
import cases from "./copy-cancellation.json" with {type:"json"};

test.each(cases)("$name",async row=>{
 const scratch=await mkdtemp(join(process.env.SEMIO_CHECKOUT_TEST_SCRATCH??tmpdir(),"cc-")),workspace=join(scratch,"w"),stop=new AbortController(),reason=Error(row.name);
 const db=new Database(":memory:");
 let ownedBase:string|undefined;
 try{
  await mkdir(workspace);await writeFile(join(workspace,row.entry),row.content);
  const environment={SEMIO_LAND_CACHE:scratch,SEMIO_LANGUAGE:"en"};
  const base=checkoutSnapshotBaseV1(workspace,environment);
  expect(existsSync(base)).toBe(false);
  ownedBase=base;
  const milestones:string[]=[];
  const check=stop.signal.throwIfAborted.bind(stop.signal);
  stop.signal.throwIfAborted=()=>{
   if(!stop.signal.aborted&&existsSync(base)&&readdirSync(base).some(name=>name.startsWith(".t")&&existsSync(join(base,name,row.entry)))){
    milestones.push("copy-observed");stop.abort(reason);
   }
   check();
  };
  await expect(captureCheckoutSnapshotV1({workspace,state:join(scratch,"state"),environment,entries:[row.entry],settle:false,signal:stop.signal,
   retention:{minimumFreeBytes:0},afterCopy:()=>{milestones.push("copy-consumed");}})).rejects.toBe(reason);
  const directories=await readdir(base,{withFileTypes:true});
  const result={milestones,remaining:directories.filter(entry=>entry.isDirectory()).map(entry=>entry.name).sort()};
  expect(result).toEqual(row.expected);
  const independent=db.query(`select json_object(
   'milestones',json((select json_group_array(value) from json_each(?))),
   'remaining',json((select json_group_array(name) from (select json_extract(value,'$.name') as name from json_each(?) where json_extract(value,'$.directory')=1 order by name)))) as result`).get(JSON.stringify(milestones),
   JSON.stringify(directories.map(entry=>({name:entry.name,directory:entry.isDirectory()})))) as {result:string};
  expect(JSON.parse(independent.result)).toEqual(row.expected);
 }finally{db.close();if(ownedBase)await rm(ownedBase,{recursive:true,force:true});await rm(scratch,{recursive:true,force:true});}
});
