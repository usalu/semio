import {test} from "bun:test";
import {existsSync,readFileSync,readdirSync} from "node:fs";
import {dirname,join,relative,sep} from "node:path";
import policy from "../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🔣️.json" with {type:"json"};
import {testFileDeclaredV1,testFileImportedRunnerV1,undeclaredTestFilesV1} from "../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧭️runner/🟦️.ts";
import {discoverProcessTestFilesV1,readProcessTestTableV1,routeProcessTestFilesV1} from "../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/🧪️testing/🗂️suites/🟦️.ts";
const root=(()=>{let d=import.meta.dir;while(!existsSync(join(d,"MODULE.bazel"))&&dirname(d)!==d)d=dirname(d);return d;})();
const out:string[]=[];let t=Date.now();const mark=(name:string)=>{out.push("PROBE "+name+" "+(Date.now()-t)+" ms");t=Date.now();};
const skipped=new Set(policy.discovery.skip);
test("PROBE: phases of the declaration law",()=>{
 const found:string[]=[];let reads=0;
 const walk=(directory:string):void=>{for(const entry of readdirSync(directory,{withFileTypes:true})){if(entry.isSymbolicLink())continue;const path=join(directory,entry.name);if(entry.isDirectory()){if(!skipped.has(entry.name))walk(path);continue;}const rel=relative(root,path).split(sep).join("/");if(/\.(?:ts|tsx|mts|js|mjs)$/u.test(entry.name)){reads++;const text=readFileSync(path,"utf8");if(testFileImportedRunnerV1(text,policy as never)!=="none")found.push(rel);}else if(entry.name.endsWith(".rs")||entry.name.endsWith("_test.go")){found.push(rel);}}};
 for(const top of policy.discovery.roots)walk(join(root,top));
 mark("walk+imports reads="+reads+" found="+found.length);
 const owned=new Set<string>();
 for(const table of policy.tables){const declared=readProcessTestTableV1(JSON.parse(readFileSync(join(root,table.table),"utf8")));mark("table "+table.id+" read");const discovered=discoverProcessTestFilesV1(join(root,table.root));mark("discover "+table.id+" "+discovered.length);const routed=routeProcessTestFilesV1(discovered,declared);mark("route "+table.id);for(const f of routed.keys())owned.add(table.root+"/"+f);}
 const missing=undeclaredTestFilesV1(found,f=>owned.has(f),policy as never);mark("undeclared="+missing.length);
 let wrong=0;for(const f of found){if(owned.has(f)||!/\.(?:ts|tsx|mts|js|mjs)$/u.test(f))continue;const d=testFileDeclaredV1(f,policy as never);const i=testFileImportedRunnerV1(readFileSync(join(root,f),"utf8"),policy as never);if(d&&i!=="none"&&i!==d.runner)wrong++;}
 mark("wrong="+wrong);
 throw new Error(out.join("\n")+"\nUNDECLARED "+missing.slice(0,15).join("\n"));
},900000);
