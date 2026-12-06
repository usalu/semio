import {createHash} from "node:crypto";
import {existsSync,readdirSync,readFileSync} from "node:fs";
import {join,parse} from "node:path";
import policy from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {runtimeParseTomlV1} from "../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";

/** 🦀️ `repo test-rust <crate>::<module>::<test>`: the smallest Cargo selection of one test path, and one invocation for every concurrent request of the same merge group.
 * @see ./🧬️schema/🔣️.json @see ../🗓️scheduler/🟦️.ts merge groups */
export type TestRustPolicyV1=Readonly<typeof policy>;
export type TestRustLanguageV1="en"|"de";
export type TestRustTargetV1=Readonly<{kind:"lib"}>|Readonly<{kind:"test";name:string}>;
export type TestRustSelectionV1=Readonly<{path:string;package:string;binary:string;target:TestRustTargetV1;filter:string}>;
export type TestRustPartV1=Readonly<{package:string;binary:string;filters:readonly string[]}>;
export type TestRustVerdictV1="ok"|"failed"|"split";
/** 📦️ A workspace package as the resolver sees it: its name, the crate name of its library and the names of its integration test targets. */
export type TestRustPackageV1=Readonly<{package:string;lib:string;tests:readonly string[]}>;

export const TEST_RUST_POLICY_V1:TestRustPolicyV1=policy;
if(validateJsonSchemaSubset(schema.definitions.Policy,policy,schema).length)throw Error("test-rust policy violates its schema");

const crateName=(name:string):string=>name.replaceAll("-","_");
const failure=(key:"unknownCrate"|"noFilter",values:Readonly<Record<string,string>>):Error=>Object.assign(Error(testRustTextV1("en",key,values)+"\n"+testRustTextV1("de",key,values)),{code:key});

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

/** ⌨️ The `repo cargo` command line of a run that serves every part: each package once, the shared target, every filter once (libtest runs a test that matches any of them exactly) and `--no-fail-fast`, so one failing binary never hides the verdict of another part. */
export function testRustArgumentsV1(target:TestRustTargetV1,parts:readonly TestRustPartV1[],rules:TestRustPolicyV1=policy):readonly string[]{
 const packages=[...new Set(parts.map(part=>part.package))],filters=[...new Set(parts.flatMap(part=>part.filters))];
 return Object.freeze([...rules.cargo.prefix,rules.cargo.verb,...packages.flatMap(name=>["-p",name]),...target.kind==="lib"?["--lib"]:["--test",target.name],...rules.cargo.always,"--",...filters,rules.cargo.exact]);
}

/** 🧺️ The merge group of a call: requests that one invocation can serve exactly, that is the same command prefix, target kind, Cargo environment and workspace. */
export function testRustGroupV1(target:TestRustTargetV1,workspace:string,environmentStamp:string,rules:TestRustPolicyV1=policy):string{
 return "test-rust:"+(target.kind==="lib"?"lib":"test="+target.name)+"#"+createHash("sha256").update(JSON.stringify({prefix:rules.cargo.prefix,always:rules.cargo.always,workspace,environmentStamp})).digest("hex").slice(0,24);
}

/** ⚖️ The verdict of every part from the output of one run: the lines between a `Running` line and the next one belong to the binary it names; a part is `ok` when every filter of it ran in its binary and passed (or is ignored), `failed` when one failed, `split` when one did not run (no test of that exact name, or the binary was not built because a neighbour failed to compile), so it asks again alone. Each part keeps the lines of its own binary. */
export function testRustVerdictsV1(output:readonly string[],parts:readonly TestRustPartV1[],rules:TestRustPolicyV1=policy):readonly Readonly<{verdict:TestRustVerdictV1;lines:readonly string[]}>[]{
 const running=new RegExp(rules.patterns.running,"u"),test=new RegExp(rules.patterns.test,"u"),sections=new Map<string,string[]>(),results=new Map<string,Map<string,string>>();
 let current:string|undefined;
 for(const line of output){
  const binary=running.exec(line)?.[1];
  if(binary!==undefined){current=binary;sections.set(binary,[...sections.get(binary)??[],line]);continue;}
  if(/^\s*Doc-tests /u.test(line)){current=undefined;continue;}
  if(current===undefined)continue;
  sections.get(current)!.push(line);
  const match=test.exec(line);
  if(match){const seen=results.get(current)??new Map<string,string>();seen.set(match[1]!,match[2]!);results.set(current,seen);}
 }
 return Object.freeze(parts.map(part=>{
  const seen=results.get(part.binary),states=part.filters.map(filter=>seen?.get(filter));
  const verdict:TestRustVerdictV1=states.some(state=>state==="FAILED")?"failed":states.some(state=>state===undefined)?"split":"ok";
  return Object.freeze({verdict,lines:Object.freeze([...sections.get(part.binary)??[]])});
 }));
}

/** 📦️ The packages of a checkout as the resolver needs them: package name, library crate name (`[lib] name` or the package name with `_`) and integration test targets (`[[test]] name`, and `tests/*.rs` unless `autotests = false`), read from the manifests of the given package directories. */
export function testRustPackagesV1(root:string,directories:ReadonlyMap<string,string>,rules:TestRustPolicyV1=policy):readonly TestRustPackageV1[]{
 return Object.freeze([...directories].sort(([left],[right])=>left<right?-1:1).map(([name,directory])=>{
  let manifest:Record<string,any>={};
  try{manifest=runtimeParseTomlV1(readFileSync(join(root,directory,rules.manifest),"utf8")) as Record<string,any>;}catch{}
  const declared=(Array.isArray(manifest.test)?manifest.test:[]).flatMap((row:{name?:unknown})=>typeof row?.name==="string"?[row.name]:[]);
  const folder=join(root,directory,rules.testsDirectory),automatic=manifest.package?.autotests===false||!existsSync(folder)?[]:readdirSync(folder,{withFileTypes:true}).filter(entry=>entry.isFile()&&entry.name.endsWith(".rs")).map(entry=>parse(entry.name).name);
  const lib=typeof manifest.lib?.name==="string"?manifest.lib.name as string:crateName(name);
  return Object.freeze({package:name,lib,tests:Object.freeze([...new Set([...declared,...automatic])].sort())});
 }));
}
