/** 🔎️ Checks split crates without compiling: module paths exist, every named crate is declared, members registered, no cycle. Run from the repository root with no argument. */
import {readFileSync,existsSync} from "node:fs";
import {join,relative,resolve,dirname} from "node:path";
const root=process.cwd(),admission="🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source";
const {readRustSourceClosureV1}=await import(join(root,admission,"🟦️.ts"));
const paint="🧰️framework/🔨️modules/🗺️surface/🎨️paint",editor="✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor",plugin="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin";
const folders=[paint,`${paint}/🎯️picking`,`${paint}/🕹️transform-tool`,`${paint}/🧭️view-aids`,`${paint}/🧭️view-turn`,editor,`${editor}/📤️export/🧵️work`,`${editor}/📬️store-preparation`,`${editor}/🤝️concurrency`,`${plugin}/🗃️document`,`${plugin}/🎞️media`,`${plugin}/🎞️media/📤️export`,`${plugin}/🧵️instance/📄️docs`,`${plugin}/🧵️instance/👷️jobs`,plugin];
const read=async(path:string)=>{const file=Bun.file(path);return await file.exists()?new Uint8Array(await file.arrayBuffer()):null;};
const parsed=new Map<string,any>();
const toml=(path:string)=>{let found=parsed.get(path);if(!found)parsed.set(path,found=Bun.TOML.parse(readFileSync(path,"utf8")));return found;};
const workspaceOf=(path:string,current:any)=>current.package?.workspace?resolve(dirname(path),current.package.workspace,"Cargo.toml"):resolve(root,"Cargo.toml");
const tables=(current:any)=>[current,...Object.values<any>(current.target??{})];
const resolved=(path:string,alias:string,stated:any)=>{let dependency:any=typeof stated==="string"?{}:stated,base=dirname(path);if(dependency.workspace){const workspace=workspaceOf(path,toml(path)),shared=toml(workspace).workspace.dependencies?.[alias];if(!shared)throw new Error(`${alias} missing in ${workspace} for ${path}`);dependency=typeof shared==="string"?{}:shared;base=dirname(workspace);}return {name:dependency.package??alias,manifest:dependency.path?resolve(base,dependency.path,"Cargo.toml"):undefined};};
const packageName=(manifest:string)=>toml(manifest).package.name;
let problems=0;const report=(text:string)=>{problems++;console.log(text);};
const manifests=folders.map(folder=>resolve(root,folder,"📦️packages/🦀️rust/Cargo.toml"));
for(const manifest of manifests){
 const current=toml(manifest),argument=current.package.name,lib=resolve(dirname(manifest),current.lib.path),own=argument.replaceAll("-","_");
 const declared=(kinds:string[])=>{const found=new Set<string>([own]);for(const table of tables(current))for(const kind of kinds)for(const [alias,stated] of Object.entries<any>(table[kind]??{})){const one=resolved(manifest,alias,stated);found.add(alias.replaceAll("-","_"));if(one.manifest){if(!existsSync(one.manifest))report(`${argument}: no manifest ${one.manifest}`);else if(packageName(one.manifest)!==one.name)report(`${argument}: ${alias} points at ${packageName(one.manifest)}`);}}return found;};
 const workspace=workspaceOf(manifest,current),members=toml(workspace).workspace.members.map((member:string)=>resolve(dirname(workspace),member,"Cargo.toml"));
 if(!members.includes(manifest))report(`${argument}: not a member of ${relative(root,workspace)}`);
 for(const test of [false,true]){
  const allowed=declared(test?["dependencies","dev-dependencies"]:["dependencies"]);
  let inputs:any[];try{inputs=await readRustSourceClosureV1([lib],resolve(root),test?["test"]:[],read,{manifestDirectory:dirname(manifest),generated:()=>undefined,compilerGenerated:()=>undefined});}catch(error){report(`${argument}: ${String((error as Error).message).slice(0,300)}`);continue;}
  for(const input of inputs){if(input.kind==="embedded")continue;const source=readFileSync(resolve(root,input.path),"utf8").replace(/\/\/.*$/gm,"").replace(/"(?:\\.|[^"\\])*"/g,'""');
   for(const match of source.matchAll(/(?<![\w$:])(?:::)?(semio_[a-z0-9_]+|semio|canvas|ui_styling|serde_json|kurbo)::/g))if(!allowed.has(match[1]!))report(`${argument}${test?" (test)":""}: ${input.path} names ${match[1]} undeclared`);}
 }
}
const state=new Map<string,number>();
const visit=(manifest:string,trail:string[])=>{if(state.get(manifest)===2)return;if(state.get(manifest)===1){report(`cycle ${[...trail,manifest].map(packageName).join(" -> ")}`);return;}state.set(manifest,1);const current=toml(manifest);for(const table of tables(current))for(const kind of ["dependencies","build-dependencies"])for(const [alias,stated] of Object.entries<any>(table[kind]??{})){const next=resolved(manifest,alias,stated).manifest;if(next)visit(next,[...trail,manifest]);}state.set(manifest,2);};
for(const manifest of manifests)visit(manifest,[]);
console.log(`problems ${problems}, manifests walked ${state.size}`);
