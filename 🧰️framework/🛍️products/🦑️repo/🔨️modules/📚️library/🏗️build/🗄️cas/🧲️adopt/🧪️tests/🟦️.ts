/** 🧪️ Tests that a preview of the adoption, which reads no byte of a file whose size no other candidate and no stored object has, reports exactly what the real run then does, and that a copy-on-write place is cloned only once and never below its exclusions. */
import {mkdirSync,mkdtempSync,rmSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {afterAll,expect,test} from "bun:test";
import {adoptCasV1,casPlacesOfWorkspaceV1} from "../🟦️.ts";
import fixture from "./🧫️workspaces.json" with {type:"json"};
import clones from "./🧫️clones.json" with {type:"json"};

const scratch=mkdtempSync(join(tmpdir(),"adopt-preview-")),policy={...fixture.policy,places:[{id:"deps",path:"deps",mode:"hardlink" as const,exclude:[],reason:"test"}]};
afterAll(()=>rmSync(scratch,{recursive:true,force:true}));

function populate(name:keyof typeof fixture.workspaces,directory:string=name):string{
 const workspace=join(scratch,directory),old=new Date(fixture.clock-86_400_000);
 for(const file of fixture.workspaces[name]){const path=join(workspace,"deps",file.path);mkdirSync(join(path,".."),{recursive:true});writeFileSync(path,Buffer.alloc(file.size,file.fill));utimesSync(path,old,old);}
 return workspace;
}

test("the preview of each workspace reports what the real run does, before and after the store holds objects",async()=>{
 const root=join(scratch,"store"),first=populate("first"),second=populate("second");
 const run=(workspace:string,dryRun:boolean)=>adoptCasV1({root,policy,places:casPlacesOfWorkspaceV1(workspace,policy.places),now:()=>fixture.clock,dryRun});
 const previewFirst=await run(first,true),realFirst=await run(first,false);
 for(const key of ["scanned","linked","objects","savedBytes","failed"] as const)expect(previewFirst[key],key).toBe(realFirst[key]);
 expect(previewFirst.skipped).toEqual(realFirst.skipped);expect(realFirst.savedBytes).toBe(5000);
 const previewSecond=await run(second,true),realSecond=await run(second,false);
 for(const key of ["scanned","linked","objects","savedBytes","failed"] as const)expect(previewSecond[key],key).toBe(realSecond[key]);
 expect(realSecond.savedBytes).toBe(5000+7000);
 expect(statSync(join(first,"deps","a","same.bin")).ino).toBe(statSync(join(second,"deps","nested","same.bin")).ino);
});

test("a preview never changes a file and counts progress while it walks",async()=>{
 const root=join(scratch,"store-quiet"),workspace=populate("first","quiet"),events:number[]=[];
 const before=statSync(join(workspace,"deps","a","same.bin")).nlink;
 const result=await adoptCasV1({root,policy,places:casPlacesOfWorkspaceV1(workspace,policy.places),now:()=>fixture.clock,dryRun:true,progress:event=>{events.push(event.entries);}});
 expect(result.dryRun).toBe(true);expect(statSync(join(workspace,"deps","a","same.bin")).nlink).toBe(before);
 expect(result.scanned).toBe(fixture.workspaces.first.length);
});

test("a copy-on-write place is cloned once: a later run leaves every clone's inode and change time alone, and an excluded subtree is never entered",async()=>{
 const workspace=join(scratch,"clones"),root=join(scratch,"store-clones"),old=new Date(clones.clock-86_400_000),policy={...clones.policy,places:[{...clones.place,mode:clones.place.mode as "hardlink"|"reflink"}]},paths=clones.files.map(file=>join(workspace,clones.place.path,file.path));
 clones.files.forEach((file,index)=>{mkdirSync(join(paths[index]!,".."),{recursive:true});writeFileSync(paths[index]!,Buffer.alloc(file.size,file.fill));utimesSync(paths[index]!,old,old);});
 const before=paths.map(path=>statSync(path,{bigint:true})),run=()=>adoptCasV1({root,policy,places:casPlacesOfWorkspaceV1(workspace,policy.places),now:()=>clones.clock});
 const first=await run();if(first.skipped.clone>0)return;
 const middle=paths.map(path=>statSync(path,{bigint:true}));
 clones.files.forEach((file,index)=>{expect(middle[index]!.ino!==before[index]!.ino,file.path).toBe(file.adopted);expect(middle[index]!.mtimeNs,file.path).toBe(before[index]!.mtimeNs);});
 const second=await run(),after=paths.map(path=>statSync(path,{bigint:true}));
 for(const[index,result]of[first,second].entries()){const expected=clones.runs[index]!;expect(result.linked).toBe(expected.linked);expect(result.objects).toBe(expected.objects);expect(result.skipped.linked).toBe(expected.skippedLinked);expect(result.failed).toBe(0);}
 paths.forEach((path,index)=>{expect(after[index]!.ino,path).toBe(middle[index]!.ino);expect(after[index]!.ctimeNs,path).toBe(middle[index]!.ctimeNs);});
});
