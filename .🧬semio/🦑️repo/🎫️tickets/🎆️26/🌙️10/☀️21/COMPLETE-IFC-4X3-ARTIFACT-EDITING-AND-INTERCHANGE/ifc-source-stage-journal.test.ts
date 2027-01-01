/** 🧪 Exercises installed and absent source preimages through an interrupted release. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdir,mkdtemp,readFile,rm,writeFile,symlink} from "node:fs/promises";
import {join,resolve} from "node:path";
import {prepareIfcSourceJournal,resumeIfcSourceJournal} from "./ifc-source-stage-journal.ts";

const digest=(bytes:string)=>createHash("sha256").update(bytes).digest("hex");
async function isolated(run:(dir:string)=>Promise<void>){
 const dir=await mkdtemp(resolve(import.meta.dirname,"🗑️generated/source-stage-"));
 try{await run(dir);}finally{await rm(dir,{recursive:true,force:true});}
}

test("complete preflight and durable replay accept both existing source and owned additions",()=>isolated(async dir=>{
 const root=join(dir,"root"),journal=join(dir,"journal");
 await mkdir(root);await writeFile(join(root,"app.ts"),"before");
 const refs=[{file:"app.ts",before:digest("before"),after:digest("after"),bytes:5},
  {file:"new.ts",before:null,after:digest("module"),bytes:6}];
 const plan={version:1,scope:"ifc-standalone-test",files:refs};
 const pin=digest(JSON.stringify(plan,null,2)+"\n");
 const prepared=await prepareIfcSourceJournal({root,journal,plan,pin,readNext:file=>file==="app.ts"?"after":"module"});
 const steps:string[]=[];
 await expect(resumeIfcSourceJournal(prepared,async()=>{},file=>{steps.push(file);throw Error("interrupted");})).rejects.toThrow("interrupted");
 expect(steps).toEqual(["new.ts"]);
 expect(await readFile(join(root,"app.ts"),"utf8")).toBe("before");
 expect(await readFile(join(root,"new.ts"),"utf8")).toBe("module");
 expect(await resumeIfcSourceJournal(prepared,async()=>{})).toEqual({changed:1,files:2});
 expect(await readFile(join(root,"app.ts"),"utf8")).toBe("after");
 expect(await resumeIfcSourceJournal(prepared,async()=>{})).toEqual({changed:0,files:2});
 await writeFile(join(journal,"1-next"),"changed");
 await expect(resumeIfcSourceJournal(prepared,async()=>{})).rejects.toThrow();
}));

test("an unowned target or symbolic-link path refuses the entire transaction",()=>isolated(async dir=>{
 const root=join(dir,"root"),journal=join(dir,"journal");
 await mkdir(root);await writeFile(join(root,"app.ts"),"old");
 const refs=[{file:"payload.ts",before:null,after:digest("new"),bytes:3},
  {file:"app.ts",before:digest("old"),after:digest("new"),bytes:3}];
 const plan={version:1,scope:"ifc-standalone-test",files:refs};
 const pin=digest(JSON.stringify(plan,null,2)+"\n");
 const prepared=await prepareIfcSourceJournal({root,journal,plan,pin,readNext:()=>"new"});
 await writeFile(join(root,"app.ts"),"collaborator");
 await expect(resumeIfcSourceJournal(prepared,async()=>{})).rejects.toThrow("unowned");
 expect(await Bun.file(join(root,"payload.ts")).exists()).toBe(false);
 if(process.platform!=="win32"){
  await rm(join(root,"app.ts"));await symlink(join(dir,"victim.ts"),join(root,"app.ts"));
  await expect(resumeIfcSourceJournal(prepared,async()=>{})).rejects.toThrow("regular");
 }
}));

test("an already applied source cut requires exact prior bytes and never rewrites live files",()=>isolated(async dir=>{
 const root=join(dir,"root"),journal=join(dir,"journal");
 await mkdir(root);
 await writeFile(join(root,"app.ts"),"after");
 await writeFile(join(root,"new.ts"),"module");
 const plan={version:1,scope:"ifc-standalone-test",files:[
  {file:"app.ts",before:digest("before"),after:digest("after"),bytes:5},
  {file:"new.ts",before:null,after:digest("module"),bytes:6},
 ]};
 const pin=digest(JSON.stringify(plan,null,2)+"\n");
 const input={root,journal,plan,pin,readNext:(file:string)=>file==="app.ts"?"after":"module"};
 await expect(prepareIfcSourceJournal(input)).rejects.toThrow("Changed predecessor");
 await expect(prepareIfcSourceJournal({...input,readPrevious:async()=>Buffer.from("incorrect")})).rejects.toThrow("Changed predecessor");
 const prepared=await prepareIfcSourceJournal({...input,readPrevious:async file=>file==="app.ts"?Buffer.from("before"):undefined});
 expect(await resumeIfcSourceJournal(prepared,async()=>{})).toEqual({changed:0,files:2});
 expect(await readFile(join(root,"app.ts"),"utf8")).toBe("after");
 expect(await readFile(join(journal,"0-before"),"utf8")).toBe("before");
 expect(await Bun.file(join(journal,"1-before")).exists()).toBe(false);
}));
