import {readFile} from "node:fs/promises";
import {dirname,join,relative,resolve} from "node:path";
const [ticket, standard]=process.argv.slice(2), root=process.cwd();
const check=await import(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts"));
const stage=join(ticket,"🗑️generated/paste-cell-access"), paths:Record<string,{candidate:string}>=await Bun.file(join(stage,"paths.json")).json(), overlay=new Map<string,Uint8Array>();
for(const [path,{candidate}] of Object.entries(paths))overlay.set(join(...path.split("/")),await readFile(join(stage,candidate)));
async function read(path:string){return overlay.get(relative(root,path))??readFile(path).catch(()=>null)}
const manifest=join(standard,"📋️packet/📦️packages/🦀️rust/Cargo.toml"), bytes=overlay.get(manifest); if(!bytes)throw Error(manifest);
const parsed=Bun.TOML.parse(new TextDecoder().decode(bytes)) as {package:{name:string};lib:{path:string};dependencies:Record<string,unknown>};
const library=resolve(root,dirname(manifest),parsed.lib.path),leaf={name:parsed.package.name,manifest,entries:[{kind:"lib" as const,path:library},{kind:"lib-test" as const,path:library}],boundary:check.limitsBoundaryV1(undefined),features:[],dependencies:Object.keys(parsed.dependencies).length};
const rows=[]; for(const [platform,architecture] of [["darwin","arm64"],["linux","x64"],["win32","x64"]] as const){const m=await check.limitsMeasureCrateV1(root,leaf,{read,platform,architecture}); if(!m)throw Error("missing measurement");const excess=check.limitsExcessV1(leaf,m);rows.push({platform,files:m.physical.files.value,bytes:m.physical.bytes.value,lines:m.lines,excess});if(excess.length)throw Error(JSON.stringify(rows));} console.log(JSON.stringify(rows));
