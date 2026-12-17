import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{dependencyImageUseReasonV1,dependencyImageUsersV1}from"../../🔗️users/🟦️.ts";

/** 🔗️ Contract: a partition that a live `node_modules` link of the checkout resolves into is never retired, including on an interrupted-retirement resume.
 * @see ../../🟦️.ts */
const here=(name:string)=>new URL("../../"+name,import.meta.url);
const text=(name:string)=>readFileSync(here(name),"utf8");

test("a mounted dependency image with a live root link is used, a link into a vanished store is not, agreeing with an independent oracle",()=>{
 for(const live of[true,false]){
  const workspace=mkdtempSync(join(tmpdir(),"semio-linked-")),image=join(workspace,".cache","b","d"),generation=join(image,"m","j","0123456789abcdef0123");
  try{
   mkdirSync(join(generation,"w","125"),{recursive:true});
   const store=join(generation,"node_modules");if(live)mkdirSync(store);
   symlinkSync(store,join(workspace,"node_modules"));symlinkSync(join(generation,"w","125","node_modules"),join(workspace,"member"));
   const kinds=dependencyImageUsersV1(workspace,image,{},workspace,()=>true).map(user=>user.kind).sort();
   const oracle=spawnSync("python3",["-I","-c","import os,sys\nw=sys.argv[1]\nl=os.path.join(w,'node_modules')\nprint(int(os.path.islink(l) and os.path.exists(l) and os.path.realpath(l).startswith(os.path.realpath(sys.argv[2])+'/')))",workspace,image],{encoding:"utf8"});
   expect(oracle.status).toBe(0);
   expect(kinds.includes("root-link")).toBe(oracle.stdout.trim()==="1");
   expect(kinds.includes("generation")).toBe(true);
   expect(dependencyImageUseReasonV1(dependencyImageUsersV1(workspace,image,{},workspace,()=>true))).toContain("generation");
  }finally{rmSync(workspace,{recursive:true,force:true});}
 }
});

test("the whole-cache reset asks the users of the image before it resumes an interrupted retirement",()=>{
 const source=text("🟦️.ts"),start=source.indexOf("export function resetRepositoryCacheNamespaceV1"),body=source.slice(start,source.indexOf("export async function openRepositoryCachePartitionV1"));
 const users=body.indexOf("dependencyImageUsersV1(workspace,declaration.directory)"),resume=body.indexOf("resumeNativePlatformRecomputableRetirementV1(");
 expect(users).toBeGreaterThan(0);expect(resume).toBeGreaterThan(users);
});
