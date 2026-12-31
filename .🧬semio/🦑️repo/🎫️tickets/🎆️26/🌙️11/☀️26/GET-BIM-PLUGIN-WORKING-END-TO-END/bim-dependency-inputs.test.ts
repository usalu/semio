import { expect,test } from "bun:test";
import { mkdir,mkdtemp,rm,writeFile } from "node:fs/promises";
import { dirname,join } from "node:path";
import { verifyBimDependencyInputPlanV1 } from "./bim-dependency-inputs.ts";
test("native dependency plan inputs match the sealed source, including missing files",async()=>{
 const root=await mkdtemp(join(import.meta.dirname,"🗑️generated","bi-")),workspace=join(root,"workspace"),source=join(root,"source"),signal=new AbortController().signal;
 try{
  for(const base of [workspace,source]){await mkdir(join(base,"p"),{recursive:true});await writeFile(join(base,"p","package.json"),"candidate");}
  const item=(path:string,kind:"file"|"directory"|"missing",bytes="")=>({path,kind,bytes:Buffer.from(bytes)});
  const rows=[item(dirname(workspace),"directory"),item(workspace,"directory"),item(join(workspace,"p"),"directory"),item(join(workspace,"p","package.json"),"file","candidate"),item(join(workspace,"p","bunfig.toml"),"missing")];
  const plan={plans:[{plan:{sources:rows}}]};
  await verifyBimDependencyInputPlanV1(workspace,source,plan,signal);
  await writeFile(join(source,"p","package.json"),"changed");
  await expect(verifyBimDependencyInputPlanV1(workspace,source,plan,signal)).rejects.toThrow(/candidate dependency input/i);
  await writeFile(join(source,"p","package.json"),"candidate");await writeFile(join(source,"p","bunfig.toml"),"unexpected");
  await expect(verifyBimDependencyInputPlanV1(workspace,source,plan,signal)).rejects.toThrow(/candidate dependency input/i);
  await rm(join(source,"p","bunfig.toml"));
  await expect(verifyBimDependencyInputPlanV1(workspace,source,{plans:[{plan:{sources:[item(join(root,"foreign"),"file","candidate")]}}]},signal)).rejects.toThrow("outside candidate");
 }finally{await rm(root,{recursive:true,force:true});}
});
