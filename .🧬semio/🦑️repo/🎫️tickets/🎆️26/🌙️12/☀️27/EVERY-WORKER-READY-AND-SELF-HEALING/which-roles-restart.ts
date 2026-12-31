/** 🔁️ Which roles of a machine restart when a stage lands: asks live's own watch of each role (`🛰️sidecar/🟦️.ts`, the same functions the machines use) for the files it follows and compares them with the files a stage changes or deletes. A role restarts when one of its files gets other bytes. Says also under which rule: `own` files follow the role's quick rule, `foreign` ones the slow rule where the role has one. Reads only.
 * Not covered: programs that are no role of the sidecar (sync, mesh, healer, start program, memory guard, scheduler of builds in other processes), the renewal of the tools (`would-promote.py`), and files that only a NEW text imports.
 * Usage: bun which-roles-restart.ts <repo root> <stage name>... */
import {existsSync,readFileSync} from "node:fs";
import {homedir} from "node:os";
import {join} from "node:path";
const [root,...stages]=process.argv.slice(2) as [string,...string[]],B=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"),S=join(B,"🌐️remote-execution/🛰️sidecar");
const side=await import(join(S,"🟦️.ts")),{sidecarClosureIgnoredV1}=await import(join(S,"🧮️closure/🟦️.ts"));
const roles=["agent","ready","graph","pool","spool","health","cache","scheduler"],follows=new Map<string,Set<string>>();
for(const role of roles)try{const watch=await side.remoteExecutionSidecarRuntimeWatchV1(role,{say:()=>{}});follows.set(role,new Set(watch.closure().files.keys()));}catch(error){console.log(`${role}: cannot be judged: ${String((error as Error).message).slice(0,160)}`);}
console.log("files followed: "+[...follows].map(([role,files])=>`${role} ${files.size}`).join(", "));
for(const name of stages){
 const folder=join(homedir(),".local/share/semio",name.endsWith("-stage")?name:name+"-stage"),stage=JSON.parse(readFileSync(join(folder,"stage.json"),"utf8")),paths:string[]=[...new Set<string>([...Object.keys(stage.bases),...stage.deletes??[]])];
 const same=(path:string):boolean=>{const now=join(root,path),next=join(folder,"tree",path);return existsSync(now)&&existsSync(next)&&readFileSync(now).equals(readFileSync(next));},touched=paths.filter(path=>existsSync(join(root,path))&&!same(path));
 console.log(`\n${name}: ${paths.length} files, ${touched.length} would change or go, ${paths.filter(path=>!existsSync(join(root,path))).length} new`);
 for(const [role,files] of follows){
  const hit=touched.filter(path=>files.has(join(root,path))&&!sidecarClosureIgnoredV1(join(root,path)));
  if(hit.length===0)continue;
  const scope=side.sidecarRestartScopeV1(role),own=hit.filter(path=>scope.own.some((part:string)=>("/"+path).includes(part))),rule=side.sidecarRestartPolicyForV1(role),minutes=(value:number)=>Math.round(value/6000)/10;
  console.log(`  ${role} RESTARTS, ${own.length>0?`own code: after ${minutes(rule.quietMilliseconds)} min of quiet, at the latest ${minutes(rule.maximumDeferralMilliseconds)}`:`foreign code: after ${minutes(scope.foreign.quietMilliseconds)} min of quiet, at the latest ${minutes(scope.foreign.maximumDeferralMilliseconds)}`} | ${hit.map(path=>path.split("🏗️build/").at(-1)).join(", ")}`);
 }
 if(![...follows.values()].some(files=>touched.some(path=>files.has(join(root,path)))))console.log("  no role restarts");
}
process.exit(0);
