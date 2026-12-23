import {readFileSync,existsSync,realpathSync,statSync} from "node:fs";
import {dirname,join,relative,resolve,sep} from "node:path";
import {readRustSourceClosureV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const root=resolve(process.cwd()),instance=join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance"),split=join(instance,"🏁️close-maintenance"),manifests=[join(instance,"📦️packages/🦀️rust/Cargo.toml"),join(split,"📦️packages/🦀️rust/Cargo.toml")],errors:string[]=[];
const data=manifests.map(path=>Bun.TOML.parse(readFileSync(path,"utf8")) as any),slash=(p:string)=>p.split(sep).join("/"),under=(base:string,path:string)=>{const d=relative(base,path);return d!==""&&d!==".."&&!d.startsWith(".."+sep);};
const names=["semio-plugin-instance-app","semio-plugin-instance-close-maintenance"];
for(const[i,row]of data.entries()){
 if(row.package?.name!==names[i])errors.push(`package ${i}: expected ${names[i]}`);
 const workspace=resolve(dirname(manifests[i]!),row.package.workspace),workspaceManifest=join(workspace,"Cargo.toml"),member=slash(relative(workspace,dirname(manifests[i]!))),workspaceData=Bun.TOML.parse(readFileSync(workspaceManifest,"utf8")) as any;
 if(!workspaceData.workspace?.members?.includes(member))errors.push(`${names[i]}: workspace member missing: ${member}`);
}
const dep=data[0].dependencies?.[names[1]],target=dep?.path&&resolve(dirname(manifests[0]!),dep.path,"Cargo.toml");if(!target||!existsSync(target)||realpathSync(target)!==realpathSync(manifests[1]!))errors.push("app dependency does not resolve to the declared split package");
const cfg=["unix",'target_os="macos"','target_arch="aarch64"'],closures: {name:string;files:number;bytes:number;lines:number;limits:any}[]=[];
for(const[i,row]of data.entries()){
 const entry=resolve(dirname(manifests[i]!),row.lib.path),limits=row.package.metadata?.semio?.["rust-source-boundary"];
 if(!limits||![limits.maxSourceBytes,limits.maxSourceFiles,limits.maxActiveLines].every((v:unknown)=>Number.isSafeInteger(v)&&Number(v)>0)){errors.push(`${names[i]}: declared source limits missing`);continue;}
 try{
  const inputs=await readRustSourceClosureV1([entry],root,cfg,async path=>{try{return readFileSync(path);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error;}},{manifestDirectory:dirname(manifests[i]!),generated:()=>undefined});
  const physical=inputs.map(input=>resolve(root,input.path)),bytes=inputs.reduce((n,input)=>n+input.bytes,0),lines=inputs.reduce((n,input)=>n+input.activeLines,0);closures.push({name:names[i]!,files:inputs.length,bytes,lines,limits});if(physical.reduce((n,path)=>n+statSync(path).size,0)!==bytes)errors.push(`${names[i]}: independent file-size total differs from closure`);
  if(bytes>limits.maxSourceBytes||inputs.length>limits.maxSourceFiles||lines>limits.maxActiveLines)errors.push(`${names[i]}: assumed-cfg closure exceeds declared limit`);
  if(i===0){const stale=physical.filter(path=>under(split,path));if(stale.length)errors.push(`app still directly mounts split sources: ${stale.map(path=>slash(relative(root,path))).join(", ")}`);if(!physical.some(path=>readFileSync(path,"utf8").includes("semio_plugin_instance_close_maintenance")))errors.push("app closure does not reference its declared split crate");}
 }catch(error){errors.push(`${names[i]}: closure refused: ${error instanceof Error?error.message:String(error)}`);}
}
console.log(JSON.stringify({version:1,scope:"assumed macOS arm64 cfg; source closure only, no compiler or full feature resolution",closures,errors},null,2));if(errors.length)process.exitCode=1;
