/** 🔒️ Resolves every workspace lock offline into a scratch copy (`cargo update --workspace` with `resolver.lockfile-path`, one at a time, live untouched) and records what would change. Usage: bun fleet-native-lock-resolve.ts <scratch directory> <report.jsonl> [--online]; `--online` downloads the missing registry index entries (needs the operator's permission) */
import {appendFileSync,copyFileSync,existsSync,mkdirSync,readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {join} from "node:path";
const [scratch,report,mode]=process.argv.slice(2) as [string,string,string?],digest=(path:string)=>createHash("sha256").update(readFileSync(path)).digest("hex");
const found=Bun.spawnSync(["find",".","(","-name","node_modules","-o","-name","target","-o","-name",".cache","-o","-name",".🧬semio",")","-prune","-o","-name","Cargo.lock","-print"]).stdout.toString().split("\n").filter(Boolean).map(path=>path.slice(2,-"/Cargo.lock".length)).filter(Boolean).filter(directory=>directory!=="Cargo.lock").sort();
const done=new Set(existsSync(report)?readFileSync(report,"utf8").split("\n").filter(Boolean).map(line=>JSON.parse(line).directory):[]);
const registry=(text:string)=>new Set(((Bun.TOML.parse(text) as any).package??[]).filter((p:any)=>p.source).map((p:any)=>`${p.name} ${p.version}`));
for(const directory of found){
 if(done.has(directory)||!existsSync(join(directory,"Cargo.toml")))continue;
 const out=join(scratch,createHash("sha256").update(directory).digest("hex").slice(0,16)),lock=join(out,"Cargo.lock"),live=join(directory,"Cargo.lock");
 mkdirSync(out,{recursive:true});copyFileSync(live,lock);
 const base=digest(live),run=Bun.spawnSync(["repo","cargo","--store=shared","--configuration=prototype","--","update","--workspace",...mode==="--online"?[]:["--offline"],"--manifest-path",`${directory}/Cargo.toml`,"--config",`resolver.lockfile-path=${JSON.stringify(lock)}`],{stdout:"pipe",stderr:"pipe"});
 const row:Record<string,unknown>={directory,base,scratch:out,exit:run.exitCode};
 if(run.exitCode!==0)row.error=run.stderr.toString().split("\n").filter(line=>/^error|required by|no matching|failed to/.test(line)).slice(0,3).join(" | ").slice(0,400);
 else if(digest(lock)!==base){const before=registry(readFileSync(live,"utf8")),after=registry(readFileSync(lock,"utf8"));row.changed=true;row.added=[...after].filter(n=>!before.has(n));row.removed=[...before].filter(n=>!after.has(n));}
 if(digest(live)!==base)row.liveMoved=true;
 appendFileSync(report,JSON.stringify(row)+"\n");
}
console.log("done",found.length);
