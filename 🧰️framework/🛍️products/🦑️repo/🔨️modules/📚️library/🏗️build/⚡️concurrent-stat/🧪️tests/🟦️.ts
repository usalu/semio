/** 🧪️ Tests for the bounded concurrent file fact reader: the answers keep the order of the paths, a missing path answers its own error, and a system oracle agrees at every width. */
import {lstatSync,mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {afterAll,expect,test} from "bun:test";
import {lstatEachV1} from "../🟦️.ts";
import fixture from "./🧫️entries.json" with {type:"json"};

const root=mkdtempSync(join(tmpdir(),"concurrent-stat-"));
afterAll(()=>rmSync(root,{recursive:true,force:true}));

test("every declared width answers the paths in order and agrees with the system oracle",async()=>{
 for(const entry of fixture.entries){
  const path=join(root,entry.path);
  if(entry.kind==="file"){mkdirSync(dirname(path),{recursive:true});writeFileSync(path,Buffer.alloc(entry.bytes!,1));}
  if(entry.kind==="directory")mkdirSync(path,{recursive:true});
  if(entry.kind==="symlink")symlinkSync(join(root,entry.target!),path);
 }
 const paths=fixture.entries.map(entry=>join(root,entry.path));
 for(const width of fixture.widths){
  const answers=await lstatEachV1(paths,width);
  expect(answers.length).toBe(paths.length);
  for(const [index,entry] of fixture.entries.entries()){
   const answer=answers[index]!;
   if(entry.kind==="absent"){expect(answer).toBeInstanceOf(Error);expect((answer as NodeJS.ErrnoException).code).toBe("ENOENT");continue;}
   const oracle=lstatSync(paths[index]!);
   expect(answer instanceof Error).toBe(false);
   const facts=answer as NonNullable<ReturnType<typeof lstatSync>>;
   expect([facts.isFile(),facts.isDirectory(),facts.isSymbolicLink(),facts.size,facts.ino]).toEqual([oracle.isFile(),oracle.isDirectory(),oracle.isSymbolicLink(),oracle.size,oracle.ino]);
  }
 }
});

test("no path and a width below one are plain answers",async()=>{
 expect(await lstatEachV1([],8)).toEqual([]);
 expect((await lstatEachV1([join(root,"z.dat")],0)).length).toBe(1);
});
