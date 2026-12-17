/** 🧰 Load only the identity-aware reaper from a hash-checked ticket stage. */
import {plugin} from "bun";
import {createHash} from "node:crypto";
import {relative} from "node:path";
import {readFileSync} from "node:fs";
const entry=await Bun.file(new URL("./🗑️generated/worker-identity-reap-modules-dec13.json",import.meta.url)).json();
const digest=value=>createHash("sha256").update(value).digest("hex");
if(digest(entry.body)!==entry.sha)throw new Error("candidate hash mismatch");
plugin({name:"identity-reaper",setup(build){build.onLoad({filter:/🧹️reap[\/]🟨️\.mjs$/u},args=>{
 const path=relative(process.cwd(),args.path).replaceAll("\\","/");
 if(path!==entry.path)return;
 if(digest(readFileSync(args.path))!==entry.base)throw new Error("local reaper base moved");
 return {contents:entry.body,loader:"js"};
});}});
