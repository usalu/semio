import {readFileSync,existsSync} from "node:fs";
import {join,relative,resolve,dirname} from "node:path";
const root=process.cwd(),limits="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits",admission="🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source";
const {limitsReadCrateV1,limitsCfgSetsV1}=await import(join(root,limits,"🦀️crates/🟦️.ts"));
const {readRustSourceClosureV1,rustSourceCountsV1}=await import(join(root,admission,"🟦️.ts"));
const {effectiveCargoSourceBoundaryV1}=await import(join(root,admission,"🎟️admission/🟦️.ts"));
const policy=(await import(join(root,limits,"../../⚡️caching/🔣️policy.json"),{with:{type:"json"}})).default.storage.sourceBoundary;
const parsed=new Map<string,any>();
const toml=(path:string)=>{let found=parsed.get(path);if(!found)parsed.set(path,found=Bun.TOML.parse(readFileSync(path,"utf8")));return found;};
const closure=(roots:string[])=>{const seen=new Set<string>(),pending=roots.map(one=>resolve(root,one));while(pending.length){const path=pending.pop()!;if(seen.has(path))continue;seen.add(path);const current=toml(path),workspace=current.package?.workspace?resolve(dirname(path),current.package.workspace,"Cargo.toml"):resolve(root,"Cargo.toml");for(const tables of [current,...Object.values<any>(current.target??{})])for(const [alias,stated] of [...Object.entries<any>(tables.dependencies??{}),...Object.entries<any>(tables["build-dependencies"]??{})]){let dependency:any=typeof stated==="string"?{}:stated,base=dirname(path);if(dependency.workspace){const shared=toml(workspace).workspace.dependencies[alias];if(!shared)throw new Error(`${alias} missing in ${workspace} for ${path}`);dependency=typeof shared==="string"?{}:shared;base=dirname(workspace);}if(dependency.path){const next=resolve(base,dependency.path,"Cargo.toml");if(!existsSync(next))throw new Error(`no manifest ${next} from ${path}`);pending.push(next);}}}return [...seen].map(path=>relative(root,path)).sort();};
const roots=process.argv.slice(2).length?process.argv.slice(2):[JSON.parse(readFileSync(join(root,"🌎️hub/🧩️compositions/🖨️raster/🧪️tests/📦️closure/🧫️fixtures/🔣️.json"),"utf8")).root];
const manifests=closure(roots);
const read=async(path:string)=>{const file=Bun.file(path);return await file.exists()?new Uint8Array(await file.arrayBuffer()):null;};
let measured=0;const rows:string[]=[];
for(const manifest of manifests){
 const crate=limitsReadCrateV1(root,manifest);if(!crate)continue;
 const sets=limitsCfgSetsV1(crate.features);
 for(const entry of crate.entries){
  if(entry.kind!=="lib")continue;
  const boundary=effectiveCargoSourceBoundaryV1(policy,crate.ownBoundary,{manifest,packageName:crate.name,target:entry.target,kind:entry.unitKind});
  let bytes=0,files=0,lines=0,error="";
  for(const set of sets){try{const counts=rustSourceCountsV1(await readRustSourceClosureV1([entry.path],resolve(root),set.cfg,read,{manifestDirectory:resolve(root,dirname(manifest)),generated:()=>undefined,compilerGenerated:()=>undefined}));bytes=Math.max(bytes,counts.bytes);files=Math.max(files,counts.files);lines=Math.max(lines,counts.lines);}catch(caught){error=String((caught as Error).message).slice(0,200);}}
  measured++;
  const share=Math.max(bytes/boundary.maxSourceBytes,files/boundary.maxSourceFiles,lines/boundary.maxActiveLines);
  if(share>0.85||error)rows.push(`${share.toFixed(3)} ${error?"ERROR "+error:share>1?"OVER":"near"} | ${crate.name} | ${bytes}/${boundary.maxSourceBytes} | ${files}/${boundary.maxSourceFiles} | ${lines}/${boundary.maxActiveLines} | ${manifest}`);
 }
 if(measured%100===0)Bun.gc(true);
}
console.log(`manifests ${manifests.length} libs ${measured}`);
console.log(rows.sort().reverse().join("\n"));
