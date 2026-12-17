/** 🧰 Load only the coordinator gate captured by the worker-stability replay. */
import {plugin} from "bun";
import {createHash} from "node:crypto";
import {relative} from "node:path";
import {readFileSync} from "node:fs";
const entry=await Bun.file(new URL("./🗑️generated/remote-capacity-coordinator-dec13.json",import.meta.url)).json();
const hash=text=>createHash("sha256").update(text).digest("hex");
if(hash(entry.body)!==entry.sha)throw Error("coordinator body changed");
plugin({name:"remote-capacity-coordinator",setup(build){build.onLoad({filter:/🎫️gate[\\/]🟦️\.ts$/u},args=>{
 const path=relative(process.cwd(),args.path).replaceAll("\\","/");
 if(path!==entry.path)return;
 const local=hash(readFileSync(args.path,"utf8"));if(local!==entry.local&&local!==entry.sha)throw Error("gate changed after capture");
 globalThis.__remoteCoordinatorGateLoaded = entry.sha;
 return {contents:entry.body,loader:"ts"};
});}});
