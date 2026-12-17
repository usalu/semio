import {access,readFile,realpath} from "node:fs/promises";
import {dirname,join,relative} from "node:path";
import {pathToFileURL} from "node:url";

const live=await realpath(process.cwd());
const frozen=await realpath(process.argv[2]??live);
const source="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const cli="🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli";
const args=["--print","cfg","-C","debug-assertions=no","--target",process.argv[3]??"aarch64-apple-darwin"];
const pinned=process.argv[4];
const command=pinned?[pinned,...args]:["repo","capacity","run","--memory=256","--language=en","--","repo","tools","exec","--light","rustc","--",...args];
const rustc=Bun.spawn(command,{stdout:"pipe",stderr:"inherit"});
const flags=(await new Response(rustc.stdout).text()).split("\n").filter(line=>/^[a-z_][a-z0-9_]*(?:="[^"]*")?$/u.test(line));
const {mergeCargoCfgFeaturesV1}=await import(pathToFileURL(join(live,dirname(source),"🎟️admission/🟦️.ts")).href);
const cfg=mergeCargoCfgFeaturesV1(flags,[]);
if(await rustc.exited||!cfg.includes("unix")&&!cfg.includes("windows"))throw Error("Actual release compiler cfg is required");
const entries={lib:"🦀️.rs",repo:"🚪️entrypoint/🦀️.rs",dispatch:"🚦️dispatcher/🦀️.rs",spawnLaw:"../📚️library/⚖️laws/🧰️direct-tool-spawn/🦀️.rs",projectedCli:"🦀️.rs"};
async function census(root:string){
 const {createRustSourceAnalysisV1,readRustSourceClosureV1,rustSourceCountsV1}=await import(pathToFileURL(join(root,source)).href);
 const manifest=join(root,cli,"📦️packages/🦀️rust/Cargo.toml"),analysis=createRustSourceAnalysisV1(),units:Record<string,any>={};
 const policyRoot=join(root,cli,"../📚️library/⚖️laws/🧰️direct-tool-spawn");
 const policy=await access(join(policyRoot,"native.rs")).then(()=>({policyFacade:"../📚️library/⚖️laws/🧰️direct-tool-spawn/native.rs"}),()=>({}));
 for(const [name,entry] of Object.entries({...entries,...policy})){
  const generated=new Set<string>();
  const shim=join(root,cli,"🧭️repo-cli/🚪️entrypoint/tool_spawns.rs");
  const read=async(path:string)=>{
   const bytes=await readFile(path).catch(error=>{if(error.code==="ENOENT")return null;throw error;});
   if(!bytes||name!=="projectedCli"||path!==shim)return bytes;
   const source=bytes.toString("utf8"),mount='#[path = "../../../📚️library/⚖️laws/🧰️direct-tool-spawn/🦀️.rs"]\nmod law;';
   if(!source.includes(mount)&&!source.includes("semio_framework_repo_tool_spawn_policy::"))throw Error("Exact direct-tool-spawn mount required for projection");
   return Buffer.from(source.replace(mount,"use semio_framework_repo_tool_spawn_policy as law;"));
  };
  const files=await readRustSourceClosureV1([join(root,cli,entry)],root,cfg,read,{manifestDirectory:name==="policyFacade"?join(policyRoot,"📦️packages/🦀️rust"):dirname(manifest),generated:()=>{},compilerGenerated:(path:string)=>generated.add(path)},analysis);
  units[name]={...rustSourceCountsV1(files),generated:[...generated].sort(),source:files.filter((f:any)=>f.kind==="source").map((f:any)=>({path:relative(cli,f.path),lines:f.activeLines,digest:f.digest})).sort((a:any,b:any)=>a.path.localeCompare(b.path))};
 }
 return units;
}
const old=await census(frozen),current=frozen===live?old:await census(live);
const matching=(first:any,second:any)=>Object.fromEntries(Object.keys(first).map(name=>{
 const before=new Map<string,any>(first[name].source.map((r:any)=>[r.path,r])),after=new Map<string,any>(second[name].source.map((r:any)=>[r.path,r]));
 return [name,[...new Set([...before.keys(),...after.keys()])].filter(path=>before.get(path)?.digest!==after.get(path)?.digest).map(path=>({path,frozen:before.get(path)?.lines??0,live:after.get(path)?.lines??0,delta:(after.get(path)?.lines??0)-(before.get(path)?.lines??0)})).sort((a,b)=>Math.abs(b.delta)-Math.abs(a.delta))];
}));
const summarize=(units:Record<string,any>)=>Object.fromEntries(Object.entries(units).map(([name,{source,...counts}])=>[name,{...counts,largest:[...source].sort((a,b)=>b.lines-a.lines).slice(0,35).map(({path,lines})=>({path,lines}))}]));
console.log(JSON.stringify({version:1,compilerCfg:cfg,frozen:summarize(old),live:summarize(current),changed:matching(old,current)}));
