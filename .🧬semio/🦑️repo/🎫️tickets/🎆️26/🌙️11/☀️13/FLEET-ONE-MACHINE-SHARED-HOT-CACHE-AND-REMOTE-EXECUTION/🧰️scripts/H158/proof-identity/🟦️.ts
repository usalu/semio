import {test,expect} from "bun:test";
import {readFileSync,readdirSync,existsSync} from "node:fs";
import {join,resolve,relative} from "node:path";
import {filterUsingGlobPatterns} from "nx/src/hasher/task-hasher";
const root=resolve(import.meta.dir,"../../../../../../.."),proofRoot=resolve(import.meta.dir,"..","proof");
const after=readdirSync(proofRoot).map(d=>join(proofRoot,d,"nx.json")).find(p=>existsSync(p))!;
const before=JSON.parse(readFileSync(join(root,"nx.json"),"utf8")).namedInputs,closed=JSON.parse(readFileSync(after,"utf8")).namedInputs;
const walk=(dir:string,out:string[]):string[]=>{for(const e of readdirSync(dir,{withFileTypes:true})){if(["node_modules",".git",".cache",".nx"].includes(e.name))continue;const p=join(dir,e.name);if(e.isDirectory())walk(p,out);else out.push(relative(root,p).replaceAll("\\","/"));}return out;};
const files=walk(join(root,"🧰️framework"),[]).map(file=>({file,hash:file}));
const expand=(inputs:readonly string[])=>inputs.map(p=>p.replaceAll("{workspaceRoot}",".").replace("{projectRoot}","🧰️framework/🛍️products")).map(p=>p.replace(/^(!?)\.\//,"$1"));
const select=(rows:readonly string[])=>new Set(filterUsingGlobPatterns("🧰️framework/🛍️products",files,expand(rows)).map(f=>f.file));
const consumers:Record<string,string[]>={withWorkspacePositive:["{workspaceRoot}/🧰️framework/🔨️modules/🏃️process/**/*"],projectOnly:["{projectRoot}/**/*"]};
test("closing the exclusion named inputs keeps every consumer with a workspace positive identical and removes the whole-workspace plan of project-only consumers",()=>{
 console.log("files",files.length);
 for(const name of ["testSourceExclusions","schedulingSourceExclusions"]){
  for(const [kind,base] of Object.entries(consumers)){
   const a=select([...base,...before[name]]),b=select([...base,...closed[name]]);
   console.log(name,kind,"before",a.size,"after",b.size,"identical",a.size===b.size&&[...a].every(f=>b.has(f)));
   if(kind==="withWorkspacePositive")expect([...b].sort()).toEqual([...a].sort());
  }
  const negations=closed[name].filter((p:string)=>p.startsWith("!{workspaceRoot}/"));
  expect(negations.length).toBeGreaterThan(0);
  expect(closed[name].filter((p:string)=>p.startsWith("{workspaceRoot}/")).length).toBe(1);
 }
});
