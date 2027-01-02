import{expect,test}from"bun:test";
import{existsSync,readFileSync}from"node:fs";
import{dirname,join,posix,resolve}from"node:path";
import{fileURLToPath}from"node:url";
import{createRequire}from"node:module";
import{captureNxAuthorizerSourcesV1,nxAuthorizerCapturedBytesV1,nxAuthorizerCapturedImportsV1,nxAuthorizerGraphCompanionsV1,nxAuthorizerGraphRosterPathV1}from"../../🟦️.ts";
import{closureRefusalCatalogPathV1,closureRefusalV1,closureSpecifierKindV1,closureTargetSchemesV1}from"../../🧭️sites/🟦️.ts";
import{astSitesV1}from"../../🧭️sites/🧪️tests/🔭️oracle/🟦️.ts";
import schema from"../../🧬️schema/🔣️.json";
import selection from"../../../../../../📦️packages/🟦️typescript/🏗️build/⌨️command/🧭️selection/🧬️schema/🔣️json/🟦️.ts";
import{buildBackendDriverUrlV1,buildBackendIdsV1}from"../../../../../../🏗️build/🔌️backends/🟦️.ts";

const posixRelative=(from:string,to:string)=>posix.relative(from,to),here=dirname(fileURLToPath(import.meta.url)),root=resolve(here,"../../../../../../../../../../.."),library="\u{1F9F0}️framework/\u{1F6CD}️products/\u{1F991}️repo/\u{1F528}️modules/\u{1F4DA}️library/",command=library+"\u{1F3D7}️build/⌨️command/";
type Row={owner:string;count:number;roots:readonly string[]};
const table=schema.$defs.ComputedImportSites.const as readonly Row[],doorMain=library+"🏗️build/🚪️door/🏃️main/🟦️.ts",kernels=Object.values(selection.properties.kernels.const as Record<string,string>).map(path=>command+path);
const compare=(left:string,right:string)=>Buffer.compare(Buffer.from(left),Buffer.from(right));

test("the remote overlay worker has a closed source closures without test runners",async()=>{
 for(const owner of [library+"🏗️build/🚉️land/👷️remote-worker/🟦️.ts"]){
  const source=await captureNxAuthorizerSourcesV1(root,owner,AbortSignal.timeout(120000));
  const paths=[...nxAuthorizerCapturedBytesV1(source).keys()];
  expect(paths).toContain(owner);
  expect(paths.some(path=>path.includes("/🔬️test-file/⌨️command/"))).toBe(false);
  expect(paths.some(path=>path.includes("/🔬️test-file/🧪️vitest/🟦️.ts"))).toBe(false);
 }
},150000);

test("the tooling authorizer closures capture without a test runner or installed package",async()=>{
 const tools=library+"⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/";
 for(const owner of [tools+"📦️runtime/🟦️.ts",tools+"📜️script.ts"]){
  const source=await captureNxAuthorizerSourcesV1(root,owner,AbortSignal.timeout(120000));
  const paths=[...nxAuthorizerCapturedBytesV1(source).keys()];
  expect(paths).toContain(owner);
  expect(paths.filter(path=>path.endsWith("/🔬️test-file/🧪️vitest/🟦️.ts")||path.includes("node_modules/")),owner).toEqual([]);
 }
},150000);

/** 🧊️ The cold walk (no memo, no installed packages) of every entry a worker captures at its workspace stage holds no test runner and no installed package path, so a worker never refuses the capture with "Concrete captured workspace path required: .../node_modules/vitest/...". */
test("the workspace-stage cold walks of the graph and authorizer entries reach no test runner or node_modules path",async()=>{
 const owners=[library+"🏗️build/🕸️graph/🟦️.ts",library+"🏗️build/🕸️graph/🕰️generations/🔌️load/🟨️.mjs",library+"🏗️build/🕸️graph/📥️inference/📦️project-nodes/🏊️project-farm/🟨️.mjs",library+"🏗️build/🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts",library+"🏗️build/📸️snapshot/🧊️frozen/📋️used/🟦️.ts"];
 for(const owner of owners){
  const source=await captureNxAuthorizerSourcesV1(root,owner,AbortSignal.timeout(120000));
  const paths=[...nxAuthorizerCapturedBytesV1(source).keys()];
  expect(paths).toContain(owner);
  expect(paths.filter(path=>path.endsWith("/\u{1F52C}\uFE0Ftest-file/\u{1F9EA}\uFE0Fvitest/\u{1F7E6}\uFE0F.ts")||path.split("/").includes("node_modules")),owner).toEqual([]);
 }
},400000);

test("the test-file command captures its Node config child without promoting Vitest packages to workspace sources",async()=>{
 const owner=library+"🏗️build/🔬️test-file/⌨️command/🟦️.ts",child=library+"🏗️build/🔬️test-file/🧪️vitest/📜️load/🟦️.ts";
 const sources=await captureNxAuthorizerSourcesV1(root,owner,AbortSignal.timeout(45000));
 const paths=[...nxAuthorizerCapturedBytesV1(sources).keys()];
 expect(paths).toContain(child);
 expect(paths.filter(path=>path.split("/").includes("node_modules"))).toEqual([]);
},50000);

test("the playground asset composition closure excludes React build tooling",async()=>{
 const owner="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🖼️assets/🧩️composition/🟦️.ts";
 const source=await captureNxAuthorizerSourcesV1(root,owner,AbortSignal.timeout(180000));
 const paths=[...nxAuthorizerCapturedBytesV1(source).keys()];
 expect(paths).toContain(owner);
 expect(paths.filter(path=>path.split("/").includes("node_modules")||path.includes("/⚛️react/🛠️build-tooling/"))).toEqual([]);
},210000);

test("the sealed conformance command captures every registered driver",async()=>{
 const owner=library+"🏗️build/📐️conformance/⌨️command/🟦️.ts";
 const source=await captureNxAuthorizerSourcesV1(root,owner,new AbortController().signal,{installed:true});
 const imports=nxAuthorizerCapturedImportsV1(root,source).get(owner);
 const drivers=buildBackendIdsV1().map(id=>posixRelative(root.replaceAll("\\","/"),fileURLToPath(buildBackendDriverUrlV1(id)).replaceAll("\\","/"))).sort(compare);
 expect(drivers.length).toBeGreaterThan(0);
 for(const path of drivers)expect(imports?.[closureTargetSchemesV1.root+path],path).toBe(path);
},120000);

/** 📦️ Locates the installed manifest of one package through the module system of the checkout, so isolated and hoisted installs both answer. */
function installedManifestV1(name:string):string{
 const resolver=createRequire(import.meta.url);
 try{return resolver.resolve(name+"/package.json");}catch{}
 let directory=dirname(resolver.resolve(name));
 for(;;){const manifest=join(directory,"package.json");if(existsSync(manifest)&&(JSON.parse(readFileSync(manifest,"utf8"))as{name?:string}).name===name)return manifest;const parent=dirname(directory);if(parent===directory)throw Error("Installed package manifest required: "+name);directory=parent;}
}

/** 🔭️ The union of every file a repository command kernel or the build door with its light commands can load, with the import maps the loader enforces. */
async function kernelClosuresV1(){
 const files=new Map<string,Uint8Array>(),imports=new Map<string,Readonly<Record<string,string>>>(),roots=new Map(table.filter(row=>row.roots.length).map(row=>[row.owner,row.roots]as const));
 for(const entry of[...kernels,doorMain]){const source=await captureNxAuthorizerSourcesV1(root,entry,new AbortController().signal,{installed:true});for(const[path,bytes]of nxAuthorizerCapturedBytesV1(source))files.set(path,bytes);for(const[path,map]of nxAuthorizerCapturedImportsV1(root,source))imports.set(path,map);}
 const roster=files.get(nxAuthorizerGraphRosterPathV1),rosterData=new Set(roster?nxAuthorizerGraphCompanionsV1(roster).companions:[]);
 return{files,imports,roots,rosterData};
}

/** 🧪️ No literal import, require, createRequire(...)(x) or resolve site of any command closure can be refused by the loader, and every computed site is declared once. */
test("the command closures contain no site the capture would refuse",async()=>{
 const{files,imports,rosterData}=await kernelClosuresV1(),undeclared:string[]=[],computed=new Map<string,number>();
 for(const[path,bytes]of files){
  if(!/\.[cm]?[jt]sx?$/u.test(path)||/\.d\.[cm]?ts$/u.test(path))continue;
  const map=imports.get(path)!,data=rosterData.has(path)&&!Object.keys(map).length,sites=astSitesV1(path,Buffer.from(bytes).toString("utf8"));
  for(const site of sites){
   if(site.form==="computed"){computed.set(path,(computed.get(path)??0)+1);continue;}if(site.anchor==="other"||data)continue;
   const specifier=site.specifier!,kind=closureSpecifierKindV1(specifier);
   if(kind==="builtin"||kind==="absolute"||kind==="scheme")continue;
   if(!Object.hasOwn(map,specifier))undeclared.push(path+" -> "+specifier);
  }
 }
 expect(undeclared.map(row=>closureRefusalV1("unresolved",{specifier:row.split(" -> ")[1],importer:row.split(" -> ")[0]},{LANG:"C"}).message.split(". ")[0]),"literal sites the loader would refuse").toEqual([]);
 const declared=new Map(table.map(row=>[row.owner,row.count]));
 const missing=[...computed].filter(([path,count])=>count>0&&declared.get(path)!==count).map(([path,count])=>closureRefusalV1("computed-site",{importer:path,detail:count+" computed site(s), table says "+(declared.get(path)??0)},{LANG:"C"}).message.split(". ")[0]);
 expect(missing.sort(compare),"computed sites outside the declared table").toEqual([]);
 const stale=table.filter(row=>row.count>0?!(computed.get(row.owner)??0):row.roots.length===0).map(row=>row.owner);
 expect(stale.sort(compare),"declared rows without a computed site in any command closure").toEqual([]);
},600000);

/** 🎥️ A data companion row the capture derives anyway is redundant and fails. */
test("declared data companions are not derivable",()=>{
 for(const row of schema.$defs.RuntimeDataCompanions.const){const owner=readFileSync(join(root,row.owner),"utf8"),base=dirname(row.owner);for(const path of row.paths){const relative=posixRelative(base,path),literal=new RegExp("([\"'`])"+(relative.startsWith(".")?relative:"./"+relative).replace(/[.*+?^${}()|[\]\\]/gu,"\\$&")+"\\1","u").test(owner);expect(path.endsWith(".json")&&(path.startsWith(base+"/\u{1F9EC}\uFE0Fschema/")||literal),"derivable JSON companion "+path).toBe(false);}}
});

/** 🏠️ Declared roots exist, enter every closure through their owner, and the derived package markers match the installed packages. */
test("declared roots and installed package markers hold",async()=>{
 const{files,imports,roots}=await kernelClosuresV1();
 for(const[owner,list]of roots){expect(files.has(owner),owner).toBe(true);for(const target of list){expect(existsSync(join(root,target)),target).toBe(true);expect(files.has(target),target).toBe(true);expect(imports.get(owner)![closureTargetSchemesV1.root+target],target).toBe(target);}}
 const markers=new Set<string>();for(const map of imports.values())for(const target of Object.values(map))if(target.startsWith(closureTargetSchemesV1.installed))markers.add(target);
 expect(markers.size).toBeGreaterThan(0);
 for(const marker of markers){const body=marker.slice(closureTargetSchemesV1.installed.length),at=body.lastIndexOf("@"),name=body.slice(0,at),version=body.slice(at+1),manifest=JSON.parse(readFileSync(installedManifestV1(name),"utf8"))as{version:string};expect(manifest.version,marker).toBe(version);}
},600000);

/** 📍️ A loader renders every refusal after authentication from the catalog image of its snapshot, so every command closure must carry the catalog file. */
test("every command closure carries the refusal catalog",async()=>{
 for(const entry of kernels){const source=await captureNxAuthorizerSourcesV1(root,entry,new AbortController().signal,{installed:true});expect([...nxAuthorizerCapturedBytesV1(source).keys()],entry).toContain(closureRefusalCatalogPathV1);}
},600000);

test("the graph roster declares its companions from captured bytes, so a roster edited after this process loaded still closes",()=>{
 const edited=new TextEncoder().encode(JSON.stringify({workspaceLibraryPath:"lib",graphAuthority:"a/x.ts",graphSelf:["a/x.ts"],graphAdditional:["b/late.json"]}));
 const row=nxAuthorizerGraphCompanionsV1(edited);
 expect(row.authority).toBe("lib/a/x.ts");
 expect(row.companions).toEqual(["lib/a/x.ts","lib/b/late.json"]);
 expect(()=>nxAuthorizerGraphCompanionsV1(new TextEncoder().encode('{"workspaceLibraryPath":"lib","graphAuthority":"a","graphSelf":[1],"graphAdditional":[]}'))).toThrow();
});

test("the installed graph authority capture holds every file its roster declares, including schema read through path arguments",async()=>{
 const owner=library+"🏗️build/🕸️graph/🔐️authority/🟦️.ts";
 const source=await captureNxAuthorizerSourcesV1(root,owner,AbortSignal.timeout(280000),{installed:true});
 const bytes=nxAuthorizerCapturedBytesV1(source),declared=nxAuthorizerGraphCompanionsV1(bytes.get(nxAuthorizerGraphRosterPathV1)!).companions;
 expect(declared).toContain(library+"🏗️build/🧬️schema/🪶️lean.json");
 for(const path of declared)expect(bytes.has(path),path).toBe(true);
},300000);

/** 🔌️ The designated script provider modules are exactly the declared roots of the provider loader's computed sites, so the capture holds every module the loader may require. */
test("the provider loader roots equal the provider designation",()=>{
 const designation=JSON.parse(readFileSync(join(root,library,"🏃️process/🔌️providers/🔣️.json"),"utf8"))as{providers:Record<string,string>};
 const expected=Object.values(designation.providers).map(path=>posix.normalize(posix.join(library,"🏃️process/🔌️providers",path))).sort(compare);
 const row=table.find(row=>row.owner==="🧰️framework/🔨️modules/🏃️process/🔌️providers/🟦️.ts");
 expect([...(row?.roots??[])].sort(compare)).toEqual(expected);
 for(const path of expected)expect(existsSync(join(root,path)),path).toBe(true);
});

/** 🚫️ A computed-site root exclusion names a sealed entry and an owner of the table, and the capture of that entry holds none of the owner's roots, while the capture of an entry without exclusion holds all of them. The pinned graph reader reads a sealed graph and never runs a script provider, and every provider reaches graph load.
 * @see ../../🧬️schema/🔣️.json `ComputedRootExclusions` */
test("a computed-site root exclusion leaves the roots of its owner out of the capture of its entry only",async()=>{
 const exclusions=schema.$defs.ComputedRootExclusions.const,sealed=schema.$defs.SealedEntries.const as readonly string[];
 expect(exclusions.length).toBeGreaterThan(0);
 for(const row of exclusions){expect(sealed,row.entry).toContain(row.entry);expect(table.find(site=>site.owner===row.owner)?.roots.length??0,row.owner).toBeGreaterThan(0);}
 const pinned=command+(selection.properties.kernels.const as Record<string,string>)["graph-pinned"],runtime=command+(selection.properties.kernels.const as Record<string,string>).runtime;
 expect(exclusions.map(row=>row.entry)).toContain(pinned);
 const owner=exclusions.find(row=>row.entry===pinned)!.owner,roots=table.find(site=>site.owner===owner)!.roots;
 const held=async(entry:string)=>new Set(nxAuthorizerCapturedBytesV1(await captureNxAuthorizerSourcesV1(root,entry,AbortSignal.timeout(300000),{installed:true})).keys());
 const [left,kept]=await Promise.all([held(pinned),held(runtime)]);
 for(const path of roots){expect(left.has(path),"pinned excludes "+path).toBe(false);expect(kept.has(path),"runtime holds "+path).toBe(true);}
 expect(left.has(owner)).toBe(true);
},900000);
