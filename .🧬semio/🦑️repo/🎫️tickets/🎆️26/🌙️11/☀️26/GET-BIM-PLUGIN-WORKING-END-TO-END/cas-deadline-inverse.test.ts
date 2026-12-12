import {plugin} from "bun";
import {readFileSync} from "node:fs";
import {resolve,join} from "node:path";
import {createHash} from "node:crypto";
const dir=import.meta.dir,w=JSON.parse(readFileSync(join(dir,"cas-401-method-witness.json"),"utf8")),path=resolve(w.path),current=readFileSync(path,"utf8"),patch=readFileSync(join(dir,"cas-401-method.patch"),"utf8"),digest=(value:string)=>createHash("sha256").update(value).digest("hex");
if(digest(current)!==w.after||digest(patch)!==w.patchSha256)throw Error("inverse source preimage mismatch");
const old=current.split(/(?<=\n)/u),lines=patch.split(/(?<=\n)/u),out:string[]=[];let i=2,pos=0;
while(i<lines.length&&lines[i]){const m=lines[i]!.match(/^@@ -\d+(?:,\d+)? \+(\d+)(?:,\d+)? @@/u);if(!m)throw Error("invalid inverse patch");const at=Number(m[1])-1;out.push(...old.slice(pos,at));pos=at;i++;while(i<lines.length&&[" ","+","-"].includes(lines[i]![0]!)){const op=lines[i]![0],value=lines[i]!.slice(1);if(op!=="-"){if(old[pos]!==value)throw Error("inverse patch preimage changed");pos++;}if(op!=="+")out.push(value);i++;}}
out.push(...old.slice(pos));const restored=out.join("");if(digest(restored)!==w.before)throw Error("inverse patch postimage mismatch");
plugin({name:"inverse-cas-diagnostic",setup(build){build.onLoad({filter:/remote-execution\/🗄️content\/🟦️\.ts$/u},args=>({contents:args.path===path?restored:readFileSync(args.path,"utf8"),loader:"ts"}));}});
await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🧪️tests/🔁️content-retry/🟦️.ts"));
