import {createHash} from "node:crypto";
import policy from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { refuseBuildV1 } from "../📖️texts/🟦️.ts";

/** 🦀️ `repo test-rust <crate>::<module>::<test>`: the smallest Cargo selection of one test path, and one invocation for every concurrent request of the same merge group.
 * @see ./🧬️schema/🔣️.json @see ../🗓️scheduler/🟦️.ts merge groups */
export type TestRustPolicyV1=Readonly<typeof policy>;
export type TestRustLanguageV1="en"|"de";
export type TestRustTargetV1=Readonly<{kind:"lib"}>|Readonly<{kind:"test";name:string}>;
export type TestRustSelectionV1=Readonly<{path:string;package:string;binary:string;target:TestRustTargetV1;filter:string}>;
export type TestRustPartV1=Readonly<{package:string;binary:string;filters:readonly string[]}>;
export type TestRustVerdictV1="ok"|"failed"|"split";
/** 📦️ A workspace package as the resolver sees it: its name, the crate name of its library, the names of its integration test targets and the manifest of its Cargo workspace (absent for the root workspace). */
export type TestRustPackageV1=Readonly<{package:string;lib:string;tests:readonly string[];workspace?:string;directory?:string}>;
/** 🗺️ A crate of the checkout as the Rust ownership graph knows it: its package name and the manifest of the Cargo workspace that owns it. */
export type TestRustCrateV1=Readonly<{name:string;workspace:string}>;

export const TEST_RUST_POLICY_V1:TestRustPolicyV1=policy;
if(validateJsonSchemaSubset(schema.definitions.Policy,policy,schema).length)throw refuseBuildV1("failed","test-rust.test-rust-policy-violates-its-schema");

const crateName=(name:string):string=>name.replaceAll("-","_");
const failure=(key:"unknownCrate"|"noFilter"|"noMatch"|"ambiguous",values:Readonly<Record<string,string|number>>):Error=>Object.assign(Error(testRustTextV1("en",key,values)+"\n"+testRustTextV1("de",key,values)),{code:key});

/** 🗣️ One text of the policy in one language. */
export function testRustTextV1(language:TestRustLanguageV1,key:keyof TestRustPolicyV1["texts"],values:Readonly<Record<string,string|number>>={}):string{
 return policy.texts[key][language].replace(/\{([A-Za-z]+)\}/gu,(match,name:string)=>name in values?String(values[name]):match);
}

/** 🎯️ The selection of one test path: the first segment names the crate (its library crate name or its package name), a second segment that names an integration test target of that package selects `--test <name>` (when a test path follows it), any other selects the library tests; the rest of the path is the exact libtest filter. */
export function testRustSelectionV1(path:string,packages:readonly TestRustPackageV1[]):TestRustSelectionV1{
 const segments=path.split("::");
 const crate=segments[0]??"",found=packages.find(row=>row.lib===crateName(crate))??packages.find(row=>crateName(row.package)===crateName(crate));
 if(found===undefined)throw failure("unknownCrate",{crate});
 const test=segments.length>2?found.tests.find(name=>crateName(name)===crateName(segments[1]!)):undefined;
 const filter=segments.slice(test===undefined?1:2).join("::");
 if(filter===""||segments.slice(1).some(segment=>segment===""))throw failure("noFilter",{path});
 return Object.freeze({path,package:found.package,binary:test===undefined?found.lib:crateName(test),target:test===undefined?{kind:"lib"} as const:{kind:"test",name:test} as const,filter});
}

/** 🧭️ The manifests of the nested Cargo workspaces a call has to describe: the owners of the crates its paths name that the described workspaces do not hold, each once in sorted order. A crate that is named by no workspace is left for the selection to refuse. */
export function testRustWorkspacesV1(crates:readonly TestRustCrateV1[],known:readonly TestRustPackageV1[],paths:readonly string[],rules:TestRustPolicyV1=policy):readonly string[]{
 const owners=new Set<string>();
 for(const path of paths){
  const name=crateName(path.split("::")[0]??"");
  if(known.some(row=>row.lib===name||crateName(row.package)===name))continue;
  for(const row of crates)if(crateName(row.name)===name&&row.workspace!==rules.rootManifest)owners.add(row.workspace);
 }
 return Object.freeze([...owners].sort());
}

/** 🧺️ The key of the workspaces a selection reaches: requests merge only when every package lives in the same Cargo workspace, so a merge group names them. */
export function testRustWorkspaceKeyV1(selections:readonly TestRustSelectionV1[],packages:readonly TestRustPackageV1[],rules:TestRustPolicyV1=policy):string{
 return [...new Set(selections.map(row=>packages.find(value=>value.package===row.package)?.workspace??rules.rootManifest))].sort().join(",");
}

/** 🧩️ The parts of the selections of one call: one per package and binary, with its filters in the order given and each once. */
export function testRustPartsV1(selections:readonly TestRustSelectionV1[]):readonly TestRustPartV1[]{
 const parts=new Map<string,{package:string;binary:string;filters:string[]}>();
 for(const row of selections){const key=row.package+"\0"+row.binary,part=parts.get(key)??{package:row.package,binary:row.binary,filters:[]};if(!part.filters.includes(row.filter))part.filters.push(row.filter);parts.set(key,part);}
 return Object.freeze([...parts.values()].map(part=>Object.freeze({...part,filters:Object.freeze(part.filters)})));
}

/** 🪪️ The one target kind of a call: every path of one call selects the library tests or the same integration test. */
export function testRustTargetV1(selections:readonly TestRustSelectionV1[]):TestRustTargetV1{
 const first=selections[0];if(first===undefined)throw Error(testRustTextV1("en","usage")+"\n"+testRustTextV1("de","usage"));
 const label=(target:TestRustTargetV1)=>target.kind==="lib"?"--lib":"--test "+target.name;
 for(const row of selections)if(label(row.target)!==label(first.target))throw Error(testRustTextV1("en","mixed",{first:label(first.target),second:label(row.target)})+"\n"+testRustTextV1("de","mixed",{first:label(first.target),second:label(row.target)}));
 return first.target;
}

function binaryOwners(parts:readonly TestRustPartV1[]){
 const owners=new Map<string,string|null>();
 for(const part of parts){
  const previous=owners.get(part.binary);
  owners.set(part.binary,previous===undefined||previous===part.package?part.package:null);
 }
 return owners;
}

/** ⌨️ The `repo cargo` command line of a run that serves every part: each package once, the shared target, every filter once (libtest runs a test that matches any of them exactly) and `--no-fail-fast`, so one failing binary never hides the verdict of another part. */
export function testRustArgumentsV1(target:TestRustTargetV1,parts:readonly TestRustPartV1[],rules:TestRustPolicyV1=policy):readonly string[]{
 const packages=[...new Set(parts.map(part=>part.package))],filters=[...new Set(parts.flatMap(part=>part.filters))];
 return Object.freeze([...rules.cargo.prefix,rules.cargo.verb,...packages.flatMap(name=>["-p",name]),...target.kind==="lib"?["--lib"]:["--test",target.name],...rules.cargo.always,...([...binaryOwners(parts).values()].includes(null)?[rules.cargo.artifactFormat]:[]),"--",...filters,rules.cargo.exact]);
}

/** 🧺️ The merge group of a call: requests that one invocation can serve exactly, that is the same command prefix, target kind, Cargo environment and workspace. */
export function testRustGroupV1(target:TestRustTargetV1,workspace:string,environmentStamp:string,rules:TestRustPolicyV1=policy):string{
 return "test-rust:"+(target.kind==="lib"?"lib":"test="+target.name)+"#"+createHash("sha256").update(JSON.stringify({prefix:rules.cargo.prefix,always:rules.cargo.always,artifactFormat:rules.cargo.artifactFormat,workspace,environmentStamp})).digest("hex").slice(0,24);
}

/** ⚖️ The verdict of every part from the output of one run: the lines between a `Running` line and the next one belong to the binary it names; a part is `ok` when every filter of it ran in its binary and passed (or is ignored), `failed` when one failed, `split` when one did not run (no test of that exact name, or the binary was not built because a neighbour failed to compile), so it asks again alone. Each part keeps the lines of its own binary. */
export function testRustVerdictsV1(output:readonly string[],parts:readonly TestRustPartV1[],rules:TestRustPolicyV1=policy,packages:ReadonlyMap<string,string>=new Map()):readonly Readonly<{verdict:TestRustVerdictV1;lines:readonly string[];unmatched:readonly string[]}>[]{
 const running=new RegExp(rules.patterns.running,"u"),test=new RegExp(rules.patterns.test,"u"),declared=binaryOwners(parts);
 const artifacts=new Map<string,string>(),sections=new Map<string,string[]>(),results=new Map<string,Map<string,string>>();
 const key=(owner:string,binary:string)=>owner+"\0"+binary;
 let current:string|undefined,started=false;
 for(const line of output){
  if(!started&&line.startsWith('{"reason":"compiler-artifact"')){
   let frame;
   try{frame=JSON.parse(line);}catch{continue;}
   const owner=packages.get(frame.package_id);
   if(owner!==undefined&&frame.profile?.test===true&&typeof frame.executable==="string"){
    const filename=frame.executable.split(/[/\\]/u).at(-1)?.replace(/\.exe$/iu,"");
    if(filename)artifacts.set(filename,owner);
   }
   continue;
  }
  const launch=running.exec(line);
  if(launch){
   started=true;
   const binary=crateName(launch[2]!),owner=declared.get(binary)??artifacts.get(launch[1]!);
   current=owner===undefined?undefined:key(owner,binary);
   if(current!==undefined){
    const lines=sections.get(current)??[];
    lines.push(line);sections.set(current,lines);
   }
   continue;
  }
  if(/^\s*Doc-tests /u.test(line)){current=undefined;continue;}
  if(current===undefined)continue;
  sections.get(current)!.push(line);
  const match=test.exec(line);
  if(match){
   const seen=results.get(current)??new Map<string,string>();
   if(seen.get(match[1]!)!=="FAILED")seen.set(match[1]!,match[2]!);
   results.set(current,seen);
  }
 }
 return Object.freeze(parts.map(part=>{
  const id=key(part.package,part.binary),seen=results.get(id),states=part.filters.map(filter=>seen?.get(filter));
  const verdict:TestRustVerdictV1=states.some(state=>state==="FAILED")?"failed":states.some(state=>state===undefined)?"split":"ok";
  const ran=sections.has(id),unmatched=ran?part.filters.filter((_,index)=>states[index]===undefined):[];
  return Object.freeze({verdict,lines:Object.freeze([...sections.get(id)??[]]),unmatched:Object.freeze(unmatched)});
 }));
}

/** 🦀️ Projects Cargo's resolved workspace members, library crate names and integration test targets. */
export function testRustPackagesV1(metadata:Readonly<{workspace_members:readonly string[];packages:readonly Readonly<{id:string;name:string;manifest_path?:string;targets:readonly Readonly<{name:string;kind:readonly string[]}>[]}>[]}>,workspace?:string):readonly (TestRustPackageV1 & {id:string})[]{
 const members=new Set(metadata.workspace_members);
 const libraries=new Set(["lib","rlib","dylib","cdylib","staticlib","proc-macro"]);
 return metadata.packages.filter(row=>members.has(row.id)).map(row=>({
  id:row.id,package:row.name,...row.manifest_path===undefined?{}:{directory:row.manifest_path.replaceAll("\\","/").replace(/\/[^/]*$/u,"")},
  lib:row.targets.find(target=>target.kind.some(kind=>libraries.has(kind)))?.name??crateName(row.name),
  tests:row.targets.filter(target=>target.kind.includes("test")).map(target=>target.name).sort(),
  ...workspace===undefined?{}:{workspace},
 })).sort((a,b)=>a.package<b.package?-1:a.package>b.package?1:0);
}

/** 🧭️ A test of the `--list` output of the workspace tests: its package, its target and its name inside the binary. */
export type TestRustListedV1=Readonly<{package:string;target:TestRustTargetV1;name:string}>;
export type TestRustQueryKindV1="qualified"|"file"|"name";

/** 🔎️ What a command line path is: a file (it has a directory separator or ends in `.rs`), a qualified path (its first segment names a crate) or a bare test name (anything else). */
export const testRustIsFileV1=(query:string):boolean=>/[\\/]/u.test(query)||query.endsWith(".rs");
export function testRustQueryKindV1(query:string,packages:readonly TestRustPackageV1[]):TestRustQueryKindV1{
 if(testRustIsFileV1(query))return"file";
 const crate=crateName(query.split("::")[0]??"");
 return query.includes("::")&&packages.some(row=>row.lib===crate||crateName(row.package)===crate)?"qualified":"name";
}

const directoryOf=(file:string,packages:readonly TestRustPackageV1[])=>{
 const path=file.replaceAll("\\","/");
 return packages.filter(row=>row.directory!==undefined&&(path===row.directory||path.startsWith(row.directory+"/"))).sort((a,b)=>b.directory!.length-a.directory!.length)[0];
};

/** 🧺️ The packages the listing run has to build: the owners of the given files when every query is a file, else the whole workspace (`workspace`). */
export function testRustListArgumentsV1(queries:readonly string[],packages:readonly TestRustPackageV1[],rules:TestRustPolicyV1=policy):readonly string[]{
 const files=queries.every(query=>testRustQueryKindV1(query,packages)==="file"),owners=files?queries.map(query=>directoryOf(query,packages)?.package):[undefined];
 const scope=owners.some(owner=>owner===undefined)?[rules.cargo.list.workspace]:[...new Set(owners as string[])].flatMap(name=>["-p",name]);
 return Object.freeze([...rules.cargo.prefix,rules.cargo.verb,...scope,...rules.cargo.list.targets,...rules.cargo.always,"--",rules.cargo.list.flag]);
}

/** 📜️ The tests of the output of `cargo test -- --list`: the lines `name: test` below the `Running` line of a library or integration test binary of a workspace package; doc tests and unknown binaries are skipped. */
export function testRustListingV1(output:readonly string[],packages:readonly TestRustPackageV1[],rules:TestRustPolicyV1=policy):readonly TestRustListedV1[]{
 const running=new RegExp(rules.patterns.running,"u"),rows:TestRustListedV1[]=[];
 let owners:{package:string;target:TestRustTargetV1}[]=[];
 for(const line of output){
  const launch=running.exec(line);
  if(launch){
   const binary=crateName(launch[2]!);
   owners=[...packages.filter(row=>row.lib===binary).map(row=>({package:row.package,target:{kind:"lib"} as TestRustTargetV1})),...packages.filter(row=>row.tests.some(name=>crateName(name)===binary)).map(row=>({package:row.package,target:{kind:"test",name:row.tests.find(name=>crateName(name)===binary)!} as TestRustTargetV1}))];
   continue;
  }
  if(/^\s*Doc-tests /u.test(line)){owners=[];continue;}
  const listed=/^(\S.*): test$/u.exec(line);
  if(listed)for(const owner of owners)rows.push(Object.freeze({...owner,name:listed[1]!}));
 }
 return Object.freeze(rows);
}

const qualified=(row:TestRustListedV1,packages:readonly TestRustPackageV1[])=>{
 const lib=packages.find(value=>value.package===row.package)?.lib??crateName(row.package);
 return row.target.kind==="lib"?lib+"::"+row.name:lib+"::"+crateName(row.target.name)+"::"+row.name;
};

/** 🧭️ The qualified test paths a bare test name (a test whose full name is or ends with it) or a source file (the tests of its module, or of the integration test it is) names in the listing; no match and several matches of a bare name are typed failures (`noMatch`, `ambiguous`) in both languages. */
export function testRustResolveV1(query:string,listed:readonly TestRustListedV1[],packages:readonly TestRustPackageV1[]):readonly string[]{
 const kind=testRustQueryKindV1(query,packages);
 if(kind==="qualified")return[query];
 const none=(scope:string)=>failure("noMatch",{query,scope}),everyTest=(name:string)=>[...new Set(listed.filter(row=>row.package===name).map(row=>qualified(row,packages)))].sort();
 if(kind==="name"){
  const found=listed.filter(row=>row.name===query||row.name.endsWith("::"+query)),paths=[...new Set(found.map(row=>qualified(row,packages)))].sort();
  if(paths.length===0){
   const crate=packages.find(row=>row.lib===crateName(query)||crateName(row.package)===crateName(query)),every=crate===undefined?[]:everyTest(crate.package);
   if(every.length===0)throw none(crate===undefined?"name":"crate");
   return every;
  }
  if(paths.length>1)throw failure("ambiguous",{query,count:paths.length,candidates:paths.slice(0,8).join(", ")+(paths.length>8?", …":"")});
  return paths;
 }
 const owner=directoryOf(query,packages);
 if(owner===undefined)throw none("file");
 if(query.replaceAll("\\","/").replace(/\/$/u,"")===owner.directory){
  const every=everyTest(owner.package);
  if(every.length===0)throw none("crate");
  return every;
 }
 const inside=query.replaceAll("\\","/").slice(owner.directory!.length+1).split("/"),stem=(name:string)=>name.replace(/\.rs$/u,"");
 let rows:readonly TestRustListedV1[]=[];
 if(inside[0]==="src"&&inside.length>1){
  const modules=inside.slice(1).map(stem);
  if(["lib","main","mod"].includes(modules.at(-1)!))modules.pop();
  const prefix=modules.join("::");
  rows=listed.filter(row=>row.package===owner.package&&row.target.kind==="lib"&&(prefix===""||row.name.startsWith(prefix+"::")));
 }else if(inside[0]==="tests"&&inside.length>1){
  const target=stem(inside[1]!);
  rows=listed.filter(row=>row.package===owner.package&&row.target.kind==="test"&&crateName(row.target.name)===crateName(target));
 }
 const paths=[...new Set(rows.map(row=>qualified(row,packages)))].sort();
 if(paths.length===0)throw none("file");
 return paths;
}

const manifestName="Cargo.toml";
const hasWorkspace=(text:string)=>/^\[workspace[\].]/mu.test(text);
const packageName=(text:string):string|undefined=>/^\[package\][^\[]*?^name\s*=\s*"([^"]+)"/mu.exec(text)?.[1];

const workspaceList=(manifest:string,key:string):string[]=>{
 const section=/^\[workspace\]\s*$([\s\S]*?)(?=^\[|(?![\s\S]))/mu.exec(manifest)?.[1]??"",list=new RegExp("^"+key+"\\s*=\\s*\\[([\\s\\S]*?)\\]","mu").exec(section)?.[1]??"";
 return [...list.matchAll(/"([^"]+)"/gu)].map(entry=>entry[1]!);
};

/** 🗂️ The crates of the nested Cargo workspaces the root manifest declares: its `[workspace] exclude` entries without wildcards, each read once as `<entry>/Cargo.toml`; the package of that manifest and the explicitly listed members of its `[workspace]` (a virtual workspace has no package of its own) each map to that manifest as their workspace. An entry without a manifest of its own names a folder of workspaces, and its direct child directories are read the same way. No walk of the tree beyond that. */
export function testRustDeclaredCratesV1(rootManifest:string|undefined,read:(directory:string)=>string|undefined,children:(directory:string)=>readonly string[]=()=>[],rules:TestRustPolicyV1=policy):readonly TestRustCrateV1[]{
 const rows=new Map<string,TestRustCrateV1>();
 const declared=workspaceList(rootManifest??"","exclude").map(entry=>entry.replaceAll("\\","/").replace(/\/$/u,"")).filter(directory=>!directory.includes("*"));
 for(const directory of declared.flatMap(directory=>read(directory)===undefined?children(directory).map(child=>directory+"/"+child):[directory])){
  const text=read(directory);
  if(text===undefined)continue;
  const members=workspaceList(text,"members").filter(member=>!member.includes("*")).map(member=>{const manifest=read(directory+"/"+member.replace(/\/$/u,""));return manifest===undefined?undefined:packageName(manifest);});
  for(const name of [packageName(text),...members])if(name!==undefined&&!rows.has(name))rows.set(name,Object.freeze({name,workspace:directory+"/"+manifestName}));
 }
 return Object.freeze([...rows.values()].sort((a,b)=>a.name<b.name?-1:a.name>b.name?1:0));
}

/** 🧭️ The manifest of the Cargo workspace of a source file (relative to the root, forward slashes): the nearest ancestor with a package gives the crate, which is its own workspace when the root manifest declares it standalone, else the nearest ancestor manifest with `[workspace]`, else the root manifest. Only ancestors of the file are read. */
export function testRustFileWorkspaceV1(file:string,read:(directory:string)=>string|undefined,declared:readonly TestRustCrateV1[],rules:TestRustPolicyV1=policy):string{
 const parts=file.replaceAll("\\","/").split("/").slice(0,-1),chain=parts.map((_,index)=>parts.slice(0,parts.length-index).join("/")).concat([""]);
 const crate=chain.find(directory=>{const text=read(directory);return text!==undefined&&packageName(text)!==undefined;});
 if(crate===undefined)return rules.rootManifest;
 const name=packageName(read(crate)!)!,standalone=declared.find(row=>row.name===name);
 if(standalone!==undefined)return standalone.workspace;
 const owner=chain.slice(chain.indexOf(crate)).find(directory=>{const text=read(directory);return text!==undefined&&hasWorkspace(text);});
 return owner===undefined||owner===""?rules.rootManifest:owner+"/"+manifestName;
}
