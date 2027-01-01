/** 🧪 Checks whether the repository scheduler serializes one publication key. */
import {expect,test} from "bun:test";
import {mkdtemp,readdir,rm} from "node:fs/promises";
import {join,resolve} from "node:path";
const generated=resolve(import.meta.dirname,"🗑️generated");
test("concurrent same-key publisher requests do not execute in parallel",async()=>{
 const temp=await mkdtemp(join(generated,"r372-scheduler-test-")),key="r372-publisher-proof-"+process.pid+"-"+Date.now();
 try{
  const program='await Bun.write(process.argv[1],"started");await Bun.sleep(1200);';
  const launch=(name:string)=>Bun.spawn(["repo","scheduler","run","--key="+key,"--class=plan","--peak-mb=1","--","repo","tools","exec","--light","bun","--","-e",program,join(temp,name)],{stdout:"pipe",stderr:"pipe"});
  const one=launch("one"),two=launch("two"),[a,b]=await Promise.all([one.exited,two.exited]);
  const outputs=await Promise.all([new Response(one.stdout).text(),new Response(one.stderr).text(),new Response(two.stdout).text(),new Response(two.stderr).text()]);
  expect([a,b],outputs.join("\n")).toEqual([0,0]);
  expect((await readdir(temp)).sort()).toHaveLength(1);
 }finally{await rm(temp,{recursive:true,force:true});}
},30000);
