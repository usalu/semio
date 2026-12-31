/** 🔒️ Names every Cargo workspace of live whose Cargo.lock no longer fits its manifests, with the lock check that `repo limits` and `repo stage lock --stale` use. Reads only. Exit 0 none, 1 some. Usage: bun lock-gaps.ts [workspace folder …] */
import {join,posix,sep} from "node:path";
const root=import.meta.dir.normalize("NFC").split(`${sep}.🧬semio${sep}`)[0]!,build=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const {asynchronousLimitsInventoryV1}=await import(join(build,"🚧️limits/📁️inventory/🟦️.ts")),{limitsAllRootsV1}=await import(join(build,"🚧️limits/🟦️.ts")),{lockCheckV1}=await import(join(build,"🚧️limits/🔒️lock/🟦️.ts")),{stageLockWorkspacesV1}=await import(join(build,"🚉️land/🎭️stage-run/🔒️lock/🫧️owners/🟦️.ts")),{runtimeParseTomlV1}=await import(join(root,"🧰️framework/📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts"));
const policy=await Bun.file(join(build,"🚧️limits/🔣️.json")).json(),only=process.argv.slice(2),parsed=new Map<string,unknown>();
const toml=(source:string):unknown=>parsed.get(source)??parsed.set(source,runtimeParseTomlV1(source)).get(source);
const {manifests}=await asynchronousLimitsInventoryV1(root,limitsAllRootsV1(root),policy),lines:string[]=[];let seen=0;
for(const [directory,{members}] of stageLockWorkspacesV1(root,manifests)){
 if(only.length&&!only.includes(directory))continue;
 seen++;
 const lock=posix.join(directory,"Cargo.lock");
 for(const finding of lockCheckV1(root,members,{toml}))if(finding.detail.lock===lock)lines.push(`lock        ${lock}: ${JSON.stringify(finding.detail)}`);
}
console.log(`${lines.length} gaps in ${seen} Cargo locks`);
for(const line of lines.sort())console.log(line);
process.exit(lines.length?1:0);
