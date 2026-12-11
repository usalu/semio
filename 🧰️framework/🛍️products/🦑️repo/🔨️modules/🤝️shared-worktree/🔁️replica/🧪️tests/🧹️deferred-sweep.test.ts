import {test,expect} from "bun:test";
import {chmod,mkdtemp,readdir,rm,writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {sweepDisplaced} from "../🛬️materialise/🟦️.ts";

test("the sweep removes what earlier replaces moved aside, even a read-only file, and keeps every other private file",async()=>{
 const dir=await mkdtemp(join(tmpdir(),"semio-sweep-"));
 try{
  await writeFile(join(dir,"displaced-a"),"old");await writeFile(join(dir,"displaced-b"),"old");await chmod(join(dir,"displaced-b"),0o444);
  await writeFile(join(dir,"staged-c"),"keep");
  await sweepDisplaced(dir);
  expect((await readdir(dir)).sort()).toEqual(["staged-c"]);
  await sweepDisplaced(join(dir,"missing"));
 }finally{await rm(dir,{recursive:true,force:true});}
});
