import { expect,test } from "bun:test";
import { existsSync,mkdtempSync,readFileSync,rmSync,writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

test("separate catalog clients share one producer while a cancelled follower leaves it running",async()=>{
 const root=mkdtempSync(join(tmpdir(),"catalog-flight-")),children:ReturnType<typeof Bun.spawn>[]=[];
 const start=(id:string)=>{const child=Bun.spawn([process.execPath,fileURLToPath(new URL("./mcp-catalog-flight-worker.ts",import.meta.url)),root,id],{cwd:process.cwd(),stdout:"ignore",stderr:"pipe"});children.push(child);return child;};
 const wait=async(id:string,marker:string,child:ReturnType<typeof Bun.spawn>)=>{const deadline=Date.now()+15000;while(!existsSync(join(root,id+"."+marker))){if(child.exitCode!==null)throw Error(id+" exited: "+await new Response(child.stderr).text());if(Date.now()>deadline)throw Error(id+" missing "+marker);await Bun.sleep(20);}};
 const mark=(id:string,marker:string)=>writeFileSync(join(root,id+"."+marker),"1");
 try{
  const leader=start("leader");await wait("leader","leader",leader);
  const follower=start("follower");await wait("follower","joined",follower);
  const cancelled=start("cancelled");await wait("cancelled","joined",cancelled);mark("cancelled","cancel");await wait("cancelled","error",cancelled);
  mark("leader","release");await wait("leader","ok",leader);await wait("follower","ok",follower);
  expect(readFileSync(join(root,"leaders"),"utf8").trim()).toBe("leader");
 }finally{for(const child of children)if(child.exitCode===null)child.kill();await Promise.all(children.map(child=>child.exited));rmSync(root,{recursive:true,force:true});}
},30000);
