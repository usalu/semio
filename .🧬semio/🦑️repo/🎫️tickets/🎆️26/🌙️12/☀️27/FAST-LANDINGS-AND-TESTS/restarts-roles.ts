/** ♻️ restarts-roles.ts <stage>...: which roles of the build sidecars restart on the machines after a landing, by the sidecar's own functions on live: the files a role watches, and whether a file is its own code (short wait) or foreign (long wait). Reads only. From the root of the checkout: bun restarts-roles.ts <stage>... A new file counts through the changed file that loads it. NOT seen: a role that runs an older program with another list, a machine's own text, services outside the sidecar (repo service host, the sync). */
import {existsSync,readFileSync,readdirSync,realpathSync} from "node:fs";
import {join} from "node:path";
const root=realpathSync(process.cwd()),side=await import(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🟦️.ts")),roles=["agent","cache","graph","pool","ready","spool","health","scheduler"] as const,minutes=(ms:number)=>`${Math.round(ms/6000)/10} min`;
const watched=new Map(roles.map(role=>[role,new Set([...side.remoteExecutionSidecarWatchV1(role).closure().files].map((entry:unknown)=>{const path=Array.isArray(entry)?String(entry[0]):String(entry);return path.startsWith("/")?path.replace(root+"/",""):path;}))] as const));
console.log("watched files: "+[...watched].map(([role,files])=>`${role} ${files.size}`).join(", "));
for(const stage of process.argv.slice(2)){
 const bases=JSON.parse(readFileSync(join(process.env.HOME!,".local/share/semio",stage,"stage.json"),"utf8")).bases as Record<string,string|null>,changed=Object.keys(bases).filter(path=>bases[path]!==null&&!path.includes("🧪️tests/"));let any=false;
 console.log("== "+stage);
 for(const role of roles){
  const inert=side.sidecarInertFragmentsV1(role) as readonly string[],hit=changed.filter(path=>watched.get(role)!.has(path)&&!inert.some(part=>("/"+path).includes(part)));if(hit.length===0)continue;any=true;
  const scope=side.sidecarRestartScopeV1(role),own=hit.filter(path=>(scope.own as readonly string[]).some(part=>("/"+path).includes(part))),rule=side.sidecarRestartPolicyForV1(role),used=own.length>0?rule:scope.foreign;
  console.log(`   ${role} restarts: ${own.length>0?"its own code":"code it only uses"}, after ${minutes(used.quietMilliseconds)} without a further change, at the latest ${minutes(used.maximumDeferralMilliseconds)} | ${hit.map(path=>path.split("/").slice(-3).join("/")).join(", ")}`);
 }
 if(!any)console.log("   no role restarts");
}
