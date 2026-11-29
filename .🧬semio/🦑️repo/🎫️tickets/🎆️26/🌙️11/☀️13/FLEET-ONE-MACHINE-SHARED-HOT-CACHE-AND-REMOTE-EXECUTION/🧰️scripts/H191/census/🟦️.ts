import {test} from "bun:test";
import {existsSync,readFileSync,readdirSync,statSync} from "node:fs";
import {dirname,join,relative,resolve,sep} from "node:path";
import {pathToFileURL} from "node:url";
const root=(()=>{let d=import.meta.dir;while(!existsSync(join(d,"MODULE.bazel"))&&dirname(d)!==d)d=dirname(d);return d;})();
const here=import.meta.dir,policy=JSON.parse(readFileSync(join(here,"policy.json"),"utf8")) as {declarations:{id:string;runner:string;environment:string;paths:string[]}[];discovery:{skip:string[]}};
const base=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file");
const {readTestFileVitestOwnersV1}=await import(pathToFileURL(join(base,"🧪️vitest/🟦️.ts")).href);
const {readTestFilePolicyV1}=await import(pathToFileURL(join(base,"🟦️.ts")).href);
const live=readTestFilePolicyV1();
const skip=new Set(policy.discovery.skip),posix=(p:string)=>p.split(sep).join("/");
const walk=(dir:string,out:string[])=>{for(const e of readdirSync(dir,{withFileTypes:true})){if(e.isSymbolicLink())continue;const p=join(dir,e.name);if(e.isDirectory()){if(!skip.has(e.name))walk(p,out);}else if(/\.(ts|tsx|mts|js|mjs)$/u.test(e.name))out.push(p);}};
const environments=new Map<string,string>();
const load=async(checkout:string,project:string,config:string)=>{
 const {repositoryVitestPolicyV1}=await import(pathToFileURL(join(checkout,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/📋️context/🔣️policy/🟦️.ts")).href);
 const directory=resolve(checkout,project),path=resolve(directory,config),previous=process.env.SEMIO_VITEST_POLICY;
 process.env.SEMIO_VITEST_POLICY=JSON.stringify(repositoryVitestPolicyV1(directory));
 try{
  const exported=((await import(pathToFileURL(path).href)) as {default?:unknown}).default,r=(typeof exported==="function"?await (exported as any)({command:"serve",mode:"test",isSsrBuild:false,isPreview:false}):exported) as any;
  environments.set(project+"\0"+config,String(r.test?.environment??"node")+(r.test?.environmentMatchGlobs?"+globs":"")+(r.test?.browser?.enabled?"+browser":""));
  return {root:posix(relative(checkout,resolve(directory,r.test?.root??r.root??dirname(path)))),include:[...(r.test?.include??[]),...(r.test?.includeSource??[])],exclude:[...(r.test?.exclude??[])]};
 }finally{if(previous===undefined)delete process.env.SEMIO_VITEST_POLICY;else process.env.SEMIO_VITEST_POLICY=previous;}
};
test("census: the Vitest environment of the config that owns every declared Vitest file",async()=>{
 const rows=policy.declarations.filter(r=>r.runner==="vitest"),files:string[]=[];const rowOf=new Map<string,string>();
 for(const row of rows)for(const path of row.paths){const abs=join(root,path),list:string[]=[];if(!existsSync(abs))continue;if(statSync(abs).isDirectory())walk(abs,list);else list.push(abs);for(const f of list){const rel=posix(relative(root,f));rowOf.set(rel,row.environment);files.push(rel);}}
 const bunImport=/from\s*["']bun:test["']/u;
 const vit=files.filter(f=>!bunImport.test(readFileSync(join(root,f),"utf8"))&&/from\s*["']vitest["']/u.test(readFileSync(join(root,f),"utf8"))).sort();
 const owners=await readTestFileVitestOwnersV1(root,vit,live,load);
 const rowsOut:string[]=[];let owned=0;const tally=new Map<string,number>();
 for(const f of vit){
  const o=owners.get(f);
  if(o===undefined){rowsOut.push("UNOWNED\t"+f);continue;}
  owned++;
  const env=environments.get(o.root+"\0"+o.config)!;
  const k=rowOf.get(f)+"|"+env;tally.set(k,(tally.get(k)??0)+1);
  rowsOut.push("OWNED\t"+rowOf.get(f)+"\t"+env+"\t"+f);
 }
 const as=(env:string)=>/jsdom|happy-dom/u.test(env)?"dom":env.includes("browser")?"browser":"node",lines:string[]=[];
 for(const l of rowsOut){const c=l.split("\t");if(c[0]==="UNOWNED"||as(c[2]!)!==c[1])lines.push((c[0]==="UNOWNED"?"U ":c[1]+">"+as(c[2]!)+" ")+c[c.length-1]!.split("/").slice(-4).join("/"));}
 throw new Error(lines.slice(0,30).join("\n")+"\nCENSUS-COUNT "+vit.length+" owned "+owned+" tally "+JSON.stringify([...tally])+" mismatches "+lines.length);
},600000);
