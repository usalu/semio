/** 🔒 Holds an existing acceptance source lane without capturing or mutating it. */
import { existsSync, lstatSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

type Engine = { snapshotTakeLaneV1: (base:string, lane:string)=>Promise<{lane:string;busy:boolean;release:()=>void}>; snapshotDigestV1: (rows:Map<string,string>)=>string };
type Options = { base:string;root:string;generated:string;tag:string;digest:string;statuses:string[];engine:Engine;ready:()=>void;poll:()=>Promise<void> };
export async function retain({base,root,generated,tag,digest,statuses,engine,ready,poll}:Options) {
 if (!/^[a-z0-9][a-z0-9-]{0,40}$/u.test(tag) || !/^sha256:[a-f0-9]{64}$/u.test(digest) || !statuses.length || new Set(statuses).size !== statuses.length || statuses.some(name=>!/^[a-z0-9][a-z0-9.-]*\.status$/u.test(name))) throw Error("Invalid retention arguments");
 const lane=`process-acceptance-${tag}`, lease=await engine.snapshotTakeLaneV1(base,lane);
 try {
  if (lease.busy || lease.lane !== lane) throw Error("Exact source lane is busy");
  if (!lstatSync(join(base,lane)).isDirectory()) throw Error("Source lane is missing");
  const receipt=JSON.parse(readFileSync(join(generated,`acceptance-source-${tag}.json`),"utf8"));
  if (receipt.version !== 1 || receipt.mode !== "root" || receipt.consistent !== true || receipt.liveRoot !== root || receipt.snapshotRoot !== join(base,lane) || receipt.digest !== digest || !Number.isSafeInteger(receipt.files) || receipt.files <= 0) throw Error("Source receipt mismatch");
  const manifest=JSON.parse(readFileSync(join(base,`${lane}.manifest.json`),"utf8"));
  if (manifest.version !== 1 || manifest.open !== false || !manifest.entries || typeof manifest.entries !== "object" || Array.isArray(manifest.entries)) throw Error("Invalid source manifest");
  const rows=new Map<string,string>();
  for (const [path,entry] of Object.entries(manifest.entries)) {
   if (!Array.isArray(entry) || typeof entry[0] !== "string" || typeof entry[1] !== "string") throw Error("Invalid source manifest entry");
   rows.set(path,entry[1]);
  }
  if (rows.size !== receipt.files || engine.snapshotDigestV1(rows) !== digest) throw Error("Source manifest digest mismatch");
  ready();
  while (!statuses.every(name=>{
   const path=join(generated,name);
   return existsSync(path) && /^[a-z-]+ status=[01]$/u.test(readFileSync(path,"utf8").trim());
  })) await poll();
 } finally { lease.release(); }
}

async function main() {
 const [tag,digest,...statuses]=process.argv.slice(2), ticket=import.meta.dir, root=resolve(ticket,"../../../../../../.."), generated=join(ticket,"🗑️generated");
 const engine=await import(pathToFileURL(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🟦️.ts")).href);
 const base=await engine.snapshotBaseV1(root), cancellation=new AbortController();
 process.on("SIGINT",()=>cancellation.abort()); process.on("SIGTERM",()=>cancellation.abort());
 await retain({base,root,generated,tag:tag??"",digest:digest??"",statuses,engine,ready:()=>console.log(`Retaining ${tag} ${digest} pid=${process.pid}`),poll:async()=>{await Bun.sleep(2000); cancellation.signal.throwIfAborted();}});
 console.log("All companion receipts terminal; source lane released");
}
if (import.meta.main) main().catch(error=>{console.error(error);process.exitCode=1;});
