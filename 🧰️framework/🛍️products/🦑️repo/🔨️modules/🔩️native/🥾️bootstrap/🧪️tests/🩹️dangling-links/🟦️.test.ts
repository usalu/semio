/** 🩹️ The bootstrap removes exactly the node_modules links that point into a vanished dependency-store generation, only when the root or repo product link dangles, so a worker whose store generation is gone can run its dependency stage again; an independent Python model agrees.
 * @see ../../🐚️.sh heal_dangling_dependency_links
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {lstatSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,symlinkSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import vectors from "./🔣️.json" with {type:"json"};

const script=readFileSync(join(import.meta.dir,"../../🐚️.sh"),"utf8");
const body=script.slice(script.indexOf("heal_dangling_dependency_links() {"),script.indexOf("#region 🔖️RepoBootstrap"));

test("the shell removal and the independent model agree on every case",()=>{
 const model=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(model.status,model.stderr).toBe(0);
 const shell=vectors.cases.map(row=>{
  const root=realpathSync(mkdtempSync(join(tmpdir(),"dangling-links-")));
  try{
   for(const link of row.links){
    const path=join(root,link.path),target=join(root,link.target);
    mkdirSync(dirname(path),{recursive:true});
    if(link.exists)mkdirSync(target,{recursive:true});
    symlinkSync(target,path);
   }
   const run=spawnSync("/bin/bash",["-c",`log(){ :; }\n${body}\nheal_dangling_dependency_links "$1"`,"heal",root]);
   expect(run.status).toBe(0);
   return row.links.map(link=>{try{lstatSync(join(root,link.path));return false;}catch{return true;}});
  }finally{rmSync(root,{recursive:true,force:true});}
 });
 const expected=vectors.cases.map(row=>row.links.map(link=>link.removed));
 expect(shell).toEqual(expected);
 expect(JSON.parse(model.stdout)).toEqual(expected);
});

test("the Windows bootstrap removes the same links under the same rule before it reads any installed command",()=>{
 const windows=readFileSync(join(import.meta.dir,"../../🔵️.ps1"),"utf8"),call=windows.indexOf("    Remove-DanglingDependencyLinks -RepoRoot $repoRoot");
 expect(call).toBeGreaterThan(windows.indexOf("#region 🧱️RepoBootstrap"));
 expect(call).toBeLessThan(windows.indexOf("$bootstrapRepo = & $nodePath $verifier"));
 const fn=windows.slice(windows.indexOf("function Remove-DanglingDependencyLinks"),windows.indexOf("function Stop-RepoPythonProcesses"));
 for(const part of['node_modules','".cache\\b\\d\\m\\j"','"🧰️framework\\🛍️products\\🦑️repo\\node_modules"','.cache','.git','.🧬semio','dangling node_modules links','verwaiste node_modules'])expect(fn).toContain(part);
 expect(fn).toContain("$entry.Delete()");
 expect(fn).not.toContain("Remove-Item");
});
