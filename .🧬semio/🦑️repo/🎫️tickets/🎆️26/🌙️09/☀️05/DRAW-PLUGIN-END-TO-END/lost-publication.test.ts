/** 🧪️ Exercises lost-file publication against occupied leaves. */
import {expect,test} from "bun:test";
import {chmod,lstat,mkdir,mkdtemp,open,readFile,readlink,rename,rm,symlink,unlink} from "node:fs/promises";
import {join,dirname} from "node:path";
import {pipeline} from "node:stream/promises";
import {unlinkOwnedLeafV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🚮️unlink/🟦️.ts";

test("lost publication replaces symlinks and read-only files without touching their targets",async()=>{
 const generated=join(import.meta.dir,"🗑️generated"); await mkdir(generated,{recursive:true});
 const root=await mkdtemp(join(generated,"lost-proof-"));
 try{
  const source=await Bun.file("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️materialise/🟦️.ts").text();
  const snippet=source.match(/async function publishLost\([\s\S]*?\n\}/)?.[0]; if(!snippet) throw Error("publishLost unavailable");
  const js=new Bun.Transpiler({loader:"ts"}).transformSync(snippet);
  let serial=0, refusals=0;
  const simulatedRename=async(from:string,to:string)=>{if(refusals>0&&from.includes(".lost-")){refusals--;throw Object.assign(new Error("busy"),{code:"EPERM"});}await rename(from,to);};
  const publish=new Function("mkdir","dirname","join","token","open","pipeline","rename","unlinkOwnedLeafV1","retrying","code","gone",js+";return publishLost")(mkdir,dirname,join,()=>String(++serial),open,pipeline,simulatedRename,unlinkOwnedLeafV1,async(job)=>{try{await job();}catch(e){if(["EPERM","EACCES","EBUSY"].includes(e.code))return e.code;throw e;}},e=>e.code,e=>e.code==="ENOENT");
  const target=join(root,"victim"),copy=join(root,"lost","file"),input=join(root,"input");
  await Bun.write(target,"untouched"); await chmod(target,0o444); await Bun.write(input,"preserved"); await mkdir(dirname(copy),{recursive:true}); await symlink(target,copy);
  await publish(copy,input,0o644);
  expect(await readFile(target,"utf8")).toBe("untouched"); expect((await lstat(target)).mode&0o777).toBe(0o444); expect(await readFile(copy,"utf8")).toBe("preserved"); expect((await lstat(copy)).isSymbolicLink()).toBe(false);
  const oracle=Bun.spawn(["repo","tools","exec","--light","python","--","-c","import os,stat,sys; a,b=sys.argv[1:]; assert open(a).read()==chr(117)+chr(110)+chr(116)+chr(111)+chr(117)+chr(99)+chr(104)+chr(101)+chr(100); assert stat.S_IMODE(os.lstat(a).st_mode)==0o444; assert open(b).read()==chr(112)+chr(114)+chr(101)+chr(115)+chr(101)+chr(114)+chr(118)+chr(101)+chr(100); assert stat.S_ISREG(os.lstat(b).st_mode)",target,copy],{stdout:"pipe",stderr:"pipe",env:{...process.env,SEMIO_READY:"off",SEMIO_LANGUAGE:"en"}}); expect(await oracle.exited).toBe(0);
  await chmod(copy,0o444); await Bun.write(input,"retry"); refusals=1; await publish(copy,input,0o644); expect(await readFile(copy,"utf8")).toBe("retry");
  refusals=2; await expect(publish(copy,input,0o644)).rejects.toThrow(); expect(await readFile(copy,"utf8")).toBe("retry");
 }finally{await rm(root,{recursive:true,force:true});}
});
