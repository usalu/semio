import {readFile} from "node:fs/promises";
import {dirname,join,relative,resolve} from "node:path";
const [ticket, standard, native]=process.argv.slice(2), root=process.cwd();
const check=await import(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts"));
const generated=join(ticket,"🗑️generated"), staged=join(generated,"paste-coverage-access"), overlay=new Map<string,Uint8Array>();
const inventory=native==="readable"?join(generated,"packet-readable/paths.json"):native?join(generated,native==="row"?"packet-row-lookup-native-inputs.json":native==="array"?"packet-coverage-array-inputs.json":native==="route"?"packet-coverage-route-inputs.json":native==="test"?"packet-coverage-test-inputs.json":"packet-coverage-retry-inputs.json"):join(staged,"paths.json");
const paths:Record<string,{candidate:string;readable?:string}>=await Bun.file(inventory).json();
for(const [path,{candidate,readable}] of Object.entries(paths)){
  if(!path.startsWith(standard+"/📋️packet/"))continue;
  const source=readable?join(generated,"packet-readable",readable):native?join(generated,"pc","tree",path):join(staged,candidate);
  overlay.set(join(...path.split("/")),await readFile(source));
}
async function read(path:string){return overlay.get(relative(root,path))??readFile(path).catch(()=>null)}
const manifest=join(standard,"📋️packet/📦️packages/🦀️rust/Cargo.toml"), bytes=overlay.get(manifest); if(!bytes)throw Error(manifest);
const parsed=Bun.TOML.parse(new TextDecoder().decode(bytes)) as {package:{name:string};lib:{path:string};dependencies:Record<string,unknown>;test?:{path:string}[]};
const library=resolve(root,dirname(manifest),parsed.lib.path),leaf={name:parsed.package.name,manifest,entries:[{kind:"lib" as const,path:library},{kind:"lib-test" as const,path:library},...(parsed.test??[]).map((test)=>({kind:"test" as const,path:resolve(root,dirname(manifest),test.path)}))],boundary:check.limitsBoundaryV1(undefined),features:[],dependencies:Object.keys(parsed.dependencies).length};
const rows=[]; for(const [platform,architecture] of [["darwin","arm64"],["linux","x64"],["win32","x64"]] as const){const m=await check.limitsMeasureCrateV1(root,leaf,{read,platform,architecture}); if(!m)throw Error("missing measurement");const excess=check.limitsExcessV1(leaf,m);rows.push({platform,files:m.physical.files.value,bytes:m.physical.bytes.value,lines:m.lines,excess});if(excess.length)throw Error(JSON.stringify(rows));} console.log(JSON.stringify(rows));
