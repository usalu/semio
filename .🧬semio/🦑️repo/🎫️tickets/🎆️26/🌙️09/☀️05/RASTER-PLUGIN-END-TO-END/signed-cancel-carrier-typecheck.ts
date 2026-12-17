import ts from "typescript";
import assert from "node:assert/strict";
import {resolve,relative} from "node:path";
import {build} from "./signed-cancel-carrier-bundle.ts";
const group=process.argv[2];assert(["handoff","worker","shell"].includes(group),"expected handoff, worker or shell");
const {original,candidate}=await build(),paths=[...candidate.keys()].filter(path=>path.endsWith(".ts"));
const selected=paths.filter(path=>group==="handoff"?path.includes("🔨️modules/🌐️browser-bundle/🎯️action-handoff/")||path.includes("📦️packages/🟦️typescript/🌐️browser-bundle/🎯️action-handoff/"):group==="worker"?path.includes("🏪️store/👷️worker/"):path.includes("🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/"));
assert(selected.length>0);
const cfg=ts.readConfigFile(resolve("tsconfig.json"),ts.sys.readFile);assert(!cfg.error);
const converted=ts.convertCompilerOptionsFromJson(cfg.config.compilerOptions,process.cwd());assert.equal(converted.errors.length,0);
const options={...converted.options,allowJs:true,types:["bun","node","react","react-dom","vite/client"],noEmit:true,incremental:false,skipLibCheck:true};
const overrides=(map:Map<string,string>)=>new Map([...map].filter(([p])=>p.endsWith(".ts")).map(([p,s])=>[resolve(p),s]));
const run=(label:string,map:Map<string,string>)=>{
 const replacement=overrides(map),host=ts.createCompilerHost(options,true),originalGet=host.getSourceFile.bind(host),read=host.readFile.bind(host);
 host.readFile=(name)=>replacement.get(resolve(name))??read(name);
 host.getSourceFile=(name,lang,onError,shouldCreate)=>{const value=replacement.get(resolve(name));return value===undefined?originalGet(name,lang,onError,shouldCreate):ts.createSourceFile(name,value,lang,true,name.endsWith(".tsx")?ts.ScriptKind.TSX:ts.ScriptKind.TS)};
 const wiring="🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🟦️.ts";const roots=group==="worker"?[...selected,wiring]:selected;
 const program=ts.createProgram(roots.map(path=>resolve(path)),options,host);
 for(const p of selected){const f=program.getSourceFile(resolve(p));assert(f,"candidate root absent: "+p);assert.equal(f.text,map.get(p),"compiler root bytes differ: "+p)}
 const diagnostics=ts.getPreEmitDiagnostics(program).filter(d=>d.category===ts.DiagnosticCategory.Error);
 const rows=diagnostics.map(d=>({file:d.file?relative(process.cwd(),d.file.fileName):"<config>",code:d.code,message:ts.flattenDiagnosticMessageText(d.messageText," ")}));
 console.log(label,JSON.stringify({roots:selected.length,files:program.getSourceFiles().length,errors:rows.length,candidateRoots:rows.filter(r=>selected.includes(r.file)),sample:rows.slice(0,8)}));
 return rows;
};
const base=run("baseline",original);Bun.gc(true);const after=run("candidate",candidate);
const key=(r:{file:string;code:number;message:string})=>JSON.stringify([r.file,r.code,r.message]);
const counts=new Map<string,number>();for(const row of base)counts.set(key(row),(counts.get(key(row))??0)+1);
const added=[];for(const row of after){const k=key(row),n=counts.get(k)??0;if(n>0)counts.set(k,n-1);else added.push(row)}
console.log("added",JSON.stringify(added));assert.equal(added.length,0,"candidate introduces TypeScript errors");
console.log("[SIGNED CANCEL TYPES]",group,"candidate has no new diagnostics");
