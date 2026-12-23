/** 🔒️ Writes the two new crates into the Cargo.lock files from their manifests. Run from the repo root with bun; idempotent. */
import {readFileSync,writeFileSync} from "node:fs";
const MC="🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/";
const CODEC=["semio-os-mcp-guest-document-codec",MC+"🏠️workspace/🗂️guest-document-codec/📦️packages/🦀️rust/Cargo.toml"] as const;
const PAIR=["semio-os-mcp-folder-pair",MC+"🏠️workspace/📨️plugin-artifact-channel/📖️folder-pair/📦️packages/🦀️rust/Cargo.toml"] as const;
const RUNTIME="semio-os-mcp-plugin-runtime",RUNTIME_MANIFEST=MC+"⚙️plugin-runtime/📦️packages/🦀️rust/Cargo.toml";
const toml=(path:string):any=>Bun.TOML.parse(readFileSync(path,"utf8")),shared=toml("Cargo.toml").workspace.dependencies??{};
function declared(manifest:string,dev:boolean):string[]{
 const parsed=toml(manifest),out=new Set<string>();
 for(const scope of [parsed,...Object.values(parsed.target??{}) as any[]])for(const key of ["dependencies","build-dependencies",...(dev?["dev-dependencies"]:[])])for(const [alias,raw] of Object.entries(scope[key]??{}) as [string,any][]){
  const spec=raw?.workspace?shared[alias]:raw;out.add(spec?.package??alias);
 }
 return [...out];
}
const nameOf=(block:string)=>/^name = "([^"]+)"/m.exec(block)![1]!,listed=(block:string)=>(/dependencies = \[\n([\s\S]*?)\n\]/.exec(block)?.[1]??"").split("\n").map(line=>line.replace(/[ ",]/g,match=>match===" "?" ":"").trim()).filter(Boolean);
const render=(rows:Iterable<string>)=>"dependencies = [\n"+[...rows].sort().map(row=>` "${row}",\n`).join("")+"]";
for(const [path,member] of [["Cargo.lock",true],["🌎️hub/Cargo.lock",false],["✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.lock",false],["✏️s/🧑‍💻dev/💡️services/Cargo.lock",false],["✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/Cargo.lock",false]] as const){
 const parts=readFileSync(path,"utf8").split("\n[[package]]\n");
 const resolve=(dependency:string):string=>{
  const rows=parts.slice(1).filter(block=>nameOf(block)===dependency);
  if(!rows.length)throw Error(`${path}: ${dependency} is not locked`);
  if(rows.length===1)return dependency;
  const local=rows.filter(block=>!block.includes("\nsource = ")),versions=(local.length?local:rows).map(block=>/^version = "([^"]+)"/m.exec(block)![1]!).sort((a,b)=>Bun.semver.order(a,b));
  return `${dependency} ${versions.at(-1)}`;
 };
 for(const [crate,manifest] of [CODEC,...(member?[PAIR]:[])]){
  if(parts.slice(1).some(block=>nameOf(block)===crate))continue;
  const block=`name = "${crate}"\nversion = "0.1.0"\n${render(declared(manifest,member).map(resolve))}\n`;
  const after=parts.findIndex((other,index)=>index>0&&nameOf(other)>crate);
  parts.splice(after<0?parts.length:after,0,block);
 }
 const at=parts.findIndex((block,index)=>index>0&&nameOf(block)===RUNTIME),old=listed(parts[at]!),wanted=declared(RUNTIME_MANIFEST,member),held=new Set(old.map(row=>row.split(" ")[0]));
 const next=[...old.filter(row=>wanted.includes(row.split(" ")[0]!)),...wanted.filter(row=>!held.has(row)).map(resolve)];
 parts[at]=parts[at]!.replace(/dependencies = \[\n[\s\S]*?\n\]/,render(next));
 writeFileSync(path,parts.join("\n[[package]]\n"));
 console.log(path,"-",old.filter(row=>!next.includes(row)),"+",next.filter(row=>!old.includes(row)));
}
