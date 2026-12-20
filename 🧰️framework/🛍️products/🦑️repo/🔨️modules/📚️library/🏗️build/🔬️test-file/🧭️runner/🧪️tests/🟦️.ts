import {Database} from "bun:sqlite";
import toolProtocol from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🔣️.json" with {type:"json"};
import nativeTable from "../../🧪️tests/native-table-ownership.json" with {type:"json"};
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,readFileSync,readdirSync} from "node:fs";
import {dirname,join,relative,sep} from "node:path";
import {testToolsUsedByFilesV1,requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {discoverProcessTestFilesV1,readProcessTestTableV1,routeProcessTestFilesV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🗂️suites/🟦️.ts";
import policy from "../../🔣️.json" with {type:"json"};
import cargoUncertainty from "./🧫️fixtures/cargo-uncertainty.json" with {type:"json"};
import singleMember from "../🗂️workspace/🧪️tests/🧫️fixtures/single-member.json" with {type:"json"};
import nativeIncludes from "./🧫️fixtures/native-includes.json" with {type:"json"};
import workspaceFallback from "./🧫️fixtures/cargo-workspace-fallback.json" with {type:"json"};
import nestedRust from "./🧫️fixtures/nested-rust.json" with {type:"json"};
import corpus from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {readTestFilePolicyV1,readTestFileTablesV1,renderTestFilePlanV1,routeTestFilesV1,testFileSuiteMembershipV1,testFileNeedV1,validateTestFileDocumentV1} from "../../🟦️.ts";
import {testFileTextV1} from "../../📖️texts/🟦️.ts";
import {testAdapterFilenames,testFeatureFilename,testTaxonomy} from "../../../../../🧪️test/🗂️taxonomy/🟦️.ts";
import {testFileCargoCountsV1,testFileCargoSelectionV1,testFileCargoTargetManifestsV1,testFileCodeV1,testFileDeclarationProblemsV1,testFileDeclaredOrRefuseV1,testFileDeclaredV1,testFileFactsV1,testFileGoSelectionV1,testFileImportedRunnerV1,testFileResolutionProblemsV1,testFileRulesV1,testFileScanV1,testFileSourceKindV1,type TestFileFactsV1} from "../🟦️.ts";

const oracle=join(import.meta.dir,"🐍️oracle","🐍️.py"),root=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const python=(command:string,input:unknown):unknown=>{
 const result=spawnSync(requireTestToolV1("python"),[oracle,command],{encoding:"utf8",input:JSON.stringify(input),maxBuffer:1<<28});
 expect(result.status,result.stderr).toBe(0);
 return JSON.parse(result.stdout);
};
const refusal=(run:()=>unknown):string|undefined=>{try{run();return undefined;}catch(error){return String((error as {key?:string}).key).replace(/^test-file\./u,"");}};
const rules=corpus.rules as never,fixtureFiles=corpus.cargo.files as Record<string,string>,reader=(path:string):string|null=>fixtureFiles[path]??null,whole={...(corpus.rules as object),home:policy.home} as never;

test("the rules derive the declaration of any file from its path and facts alone, exactly as the independent Python reading says: the matching rules, the runner, the environment (a config's, or the exception's), the needs",()=>{
 const theirs=python("resolution",{rules:corpus.rules,cases:corpus.resolution}) as {rules:string[];declared:Record<string,unknown>|null}[];
 for(const [at,row] of corpus.resolution.entries()){
  const facts=row.facts as TestFileFactsV1;
  expect(testFileRulesV1(row.file,facts,rules).map(rule=>rule.id),row.id).toEqual(theirs[at]!.rules);
  expect(testFileDeclaredV1(row.file,facts,rules)??null,row.id).toEqual(theirs[at]!.declared as never);
 }
 const at=(id:string)=>testFileDeclaredV1(corpus.resolution.find(row=>row.id===id)!.file,corpus.resolution.find(row=>row.id===id)!.facts as never,rules);
 expect(at("vitest-config-dom"),"an owned Vitest file follows its config").toMatchObject({runner:"vitest",environment:"dom",declaration:"vitest-config"});
 expect(at("bun-beats-config"),"a Bun file is node whoever owns it").toMatchObject({runner:"bun-test",environment:"node"});
 expect(at("vitest-unowned-dom")?.declaration).toBe("vitest-unowned-dom");
 expect(at("exception-node"),"an exception replaces the environment of its rule").toMatchObject({runner:"vitest",environment:"node",declaration:"vitest-unowned-dom"});
 expect(at("ticket-vitest-import"),"a ticket test runs under Bun").toMatchObject({runner:"bun-test",environment:"node",declaration:"tickets"});
 expect(at("rust-needs-union")?.needs).toEqual({managed:["rust","cargo-nextest"],conditions:["case-sensitive-file-system"]});
 for(const id of ["table-vitest-refused","both-imports","no-import-no-owner","sibling-prefix-is-not-tickets","extension-filters","python-has-no-rule"])expect(at(id),id).toBeUndefined();
});

test("the source of an unowned Vitest file says what DOM it needs, by the patterns of the policy and by its code with comments, strings and typeof guards removed, as the independent Python reading says",()=>{
 expect(corpus.rules.sources).toEqual(policy.sources);
 const theirs=python("source",{rules:corpus.rules,cases:corpus.sources}) as string[];
 for(const [at,row] of corpus.sources.entries())expect(testFileSourceKindV1(row.text,corpus.rules.sources),row.id).toBe(theirs[at] as never);
 const kind=(id:string)=>testFileSourceKindV1(corpus.sources.find(row=>row.id===id)!.text,corpus.rules.sources);
 expect([kind("pragma-browser"),kind("playwright")]).toEqual(["browser","browser"]);
 expect([kind("pragma-jsdom"),kind("testing-library"),kind("react-dom"),kind("document-call"),kind("html-element-type"),kind("template-substitution"),kind("unguarded-local-storage"),kind("window-assignment")]).toEqual(Array(8).fill("dom"));
 expect([kind("testing-library-in-string"),kind("jsdom-in-template"),kind("registrator-in-string")],"a DOM library named in a string is not imported").toEqual(Array(3).fill("plain"));
 expect([kind("registrator-in-code"),kind("playwright-import-after-string")]).toEqual(["dom","browser"]);
 expect([kind("vi-hoisted"),kind("import-original"),kind("mock-factory-arrow")],"Vitest-only API Bun does not run").toEqual(Array(3).fill("api"));
 expect([kind("mock-without-factory"),kind("api-in-string")],"a plain mock or the text of a string is not Vitest-only API").toEqual(Array(2).fill("plain"));
 expect(kind("dom-beats-api")).toBe("dom");
 expect([kind("domain-document-variable"),kind("document-in-comment"),kind("document-in-string"),kind("typeof-guard"),kind("window-equality"),kind("block-comment"),kind("plain")]).toEqual(Array(7).fill("plain"));
 expect([kind("vitest-factory"),kind("vitest-hoisted")]).toEqual(["api","api"]);
 expect([kind("vitest-plain-mock"),kind("vitest-api-in-string")]).toEqual(["plain","plain"]);
 expect(testFileCodeV1("a // c\nb /* d */ \"s\" `t${x}u` 'q'")).toBe("a \nb  \"\" `` x  ''");
});

test("a file with no rule is refused with the typed bilingual fault that names the policy and what the file imports and who owns it, and never runs under a guessed runner",()=>{
 const facts={imported:"none",owner:"nobody",source:"plain"} as const;
 expect(refusal(()=>testFileDeclaredOrRefuseV1("other/a.ts",facts,whole))).toBe("runner.undeclared");
 try{testFileDeclaredOrRefuseV1("other/a.ts",{...facts,imported:"both"},whole);}catch(error){
  const values=(error as {values?:Record<string,string>}).values;
  expect(values).toEqual({file:"other/a.ts",table:policy.home,imported:"both",owner:"nobody"});
  expect(existsSync(join(root,policy.home))).toBe(true);
 }
 for(const language of ["en","de"] as const)expect(testFileTextV1(language,"runner.undeclared",{file:"a.ts",table:policy.home,imported:"both",owner:"nobody"})).toContain(policy.home);
 const tables=readTestFileTablesV1(root);
 expect(refusal(()=>routeTestFilesV1(root,["no-such-tree/a.ts"],tables,policy as never,"darwin",()=>"",new Map())),"a source that imports no runner").toBe("runner.undeclared");
 expect(refusal(()=>routeTestFilesV1(root,["pkg/a.ts"],tables,policy as never,"darwin",()=>"import {it} from \"vitest\";\nimport {test} from \"bun:test\";",new Map())),"a source that imports two runners").toBe("runner.undeclared");
});

test("suite membership agrees with the route before Vitest config discovery",()=>{
 const tables=readTestFileTablesV1(root),owned="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧪️tests/🎟️parent/🟦️.ts",unowned="other/🟦️.ts",read=()=>"import {test} from \"bun:test\";";
 expect(testFileSuiteMembershipV1(owned,tables,policy as never)).toBe(true);
 expect(routeTestFilesV1(root,[owned],tables,policy as never,"darwin",read).some(row=>row.mode==="suite")).toBe(true);
 expect(testFileSuiteMembershipV1(unowned,tables,policy as never)).toBe(false);
 expect(testFileSuiteMembershipV1("🧰️framework/🔨️modules/🏃️process/🧪️testing/📥️invocation/🧪️tests/🧫️declared/🟦️.ts",tables,policy as never)).toBe(false);
 expect(testFileSuiteMembershipV1("🧰️framework/🔨️modules/🏃️process/🧪️testing/📥️invocation/🧪️tests/🐍️.py",tables,policy as never)).toBe(false);
 expect(routeTestFilesV1(root,[unowned],tables,policy as never,"darwin",read).some(row=>row.mode==="suite")).toBe(false);
});

test("a source's imports name the one runner it runs under, whatever route reaches it: Bun, an unowned Vitest file for Node under Bun, an unowned DOM one refused, an owned one through its config",()=>{
 const imports=python("imports",{rules:corpus.rules,cases:corpus.imports}) as string[];
 expect(imports).toEqual(corpus.imports.map(row=>row.expected));
 for(const [at,row] of corpus.imports.entries())expect(testFileImportedRunnerV1(row.text,rules),row.id).toBe(imports[at] as never);
 const runnerOf=(id:string)=>testFileImportedRunnerV1(corpus.imports.find(row=>row.id===id)!.text,rules);
 expect(["vitest-in-single-quoted-string","vitest-in-double-quoted-string","bun-in-template","vitest-in-comments","export-from-is-no-import","dynamic-import-is-no-import","identifier-ending-in-import"].map(runnerOf),"a string, a template, a comment, a re-export or a dynamic import is no import").toEqual(Array(7).fill("none"));
 expect([runnerOf("real-bun-and-vitest-string"),runnerOf("multi-line-vitest"),runnerOf("type-import-vitest"),runnerOf("vitest-after-string-with-quote")],"a real import counts whatever strings surround it").toEqual(["bun-test","vitest","vitest","vitest"]);
 const scan=testFileScanV1("// a\nimport x from \"y\"; const s = 'import z from \"w\"'; /* b */");
 expect([scan.imports,scan.comments]).toEqual([["import x from \"y\""],["// a","/* b */"]]);
 const tables=readTestFileTablesV1(root),route=(text:string,owners=new Map<string,{root:string;config:string;environment:"node"|"dom"|"browser"}>())=>routeTestFilesV1(root,["pkg/a.ts"],tables,policy as never,"darwin",()=>text,owners);
 expect(route("import {it} from \"bun:test\";")[0]).toMatchObject({mode:"plain",runner:"bun-test",environment:"node"});
 expect(route("import * as bun from \"bun:test\";")[0]).toMatchObject({mode:"plain",runner:"bun-test",environment:"node"});
 expect(route("import {it} from \"vitest\";")[0],"a Vitest file for Node that no config owns runs under Bun, which resolves Vitest imports").toMatchObject({mode:"plain",runner:"vitest",environment:"node",suite:"plain"});
 expect(refusal(()=>route("// @vitest-environment jsdom\nimport {it} from \"vitest\";")),"a Vitest file for a DOM needs a config that provides it").toBe("runner.vitest-unowned");
 expect(route("import {it} from \"vitest\";",new Map([["pkg/a.ts",{root:"pkg",config:"c.ts",environment:"dom"}]]))[0]).toMatchObject({mode:"vitest",environment:"dom",vitestConfig:"c.ts"});
 expect(route("import {it} from \"bun:test\";",new Map([["pkg/a.ts",{root:"pkg",config:"c.ts",environment:"dom"}]]))[0],"a Bun file inside a Vitest config's include stays Bun").toMatchObject({mode:"plain",runner:"bun-test",environment:"node"});
});

test("a Rust test file maps to the smallest cargo selection through the manifests around it, a Go file to its package, and cargo's counts add up, as the independent Python reading says",()=>{
 const theirs=python("cargo",{rules:corpus.rules,files:corpus.cargo.files,moduleOwners:corpus.cargo.moduleOwners,uncertainModuleOwners:corpus.cargo.uncertainModuleOwners,cases:corpus.cargo.cases}) as Record<string,unknown>[];
 for(const [at,row] of corpus.cargo.cases.entries()){
  const expected=theirs[at]!;
  if("refusal" in expected){expect(refusal(()=>testFileCargoSelectionV1(row.file,reader,rules)),row.id).toBe(expected.refusal as string);continue;}
  const mine=testFileCargoSelectionV1(row.file,reader,rules);
  expect(mine.arguments.slice(4,7),row.id).toEqual(["test","--manifest-path",mine.manifest]);
  expect({crate:mine.crate,kind:mine.kind,target:mine.target,manifest:mine.manifest,arguments:mine.arguments},row.id).toEqual(expected as never);
  expect(mine.program).toBe("repo");
  expect(mine.arguments.slice(0,4)).toEqual(["cargo","--store=shared","--configuration=prototype","--"]);
 }
 expect(testFileCargoSelectionV1("crates/a/🧪️tests/included.rs",reader,rules).target).toBe("original-b");
 expect(refusal(()=>testFileCargoSelectionV1("crates/a/🧪️tests/🦀️.rs",reader,rules))).toBe("runner.cargo-ambiguous");
 expect(refusal(()=>testFileCargoSelectionV1("crates/a/🧪️tests/shared.rs",reader,rules))).toBe("runner.cargo-ambiguous");
 expect(refusal(()=>testFileCargoSelectionV1("crates/a/🧪️tests/conditional.rs",reader,rules))).toBe("runner.cargo-conditional");
 for(const name of ["comment","string","nested"])expect(refusal(()=>testFileCargoSelectionV1("crates/a/🧪️tests/"+name+".rs",reader,rules)),name).toBe("runner.cargo-target");
 const goFiles=corpus.go.files as Record<string,string>,goTheirs=python("go",{rules:corpus.rules,files:corpus.go.files,cases:corpus.go.cases}) as Record<string,unknown>[];
 for(const [at,row] of corpus.go.cases.entries()){
  const expected=goTheirs[at]!,goRead=(path:string):string|null=>goFiles[path]??null;
  if("refusal" in expected){expect(refusal(()=>testFileGoSelectionV1(row.file,goRead,rules)),row.id).toBe(expected.refusal as string);continue;}
  const mine=testFileGoSelectionV1(row.file,goRead,rules);
  expect({directory:mine.directory,manifest:mine.manifest,arguments:mine.arguments},row.id).toEqual(expected as never);
  expect(mine.program).toBe("go");
 }
 const counts=python("counts",{rules:corpus.rules,cases:corpus.counts}) as ({pass:number;fail:number}|null)[];
 for(const [at,row] of corpus.counts.entries())expect(testFileCargoCountsV1(row.output)??null,row.id).toEqual(counts[at] as never);
});

test("nested literal Rust modules resolve through inline paths and reject conditions",()=>{
 const fixture=nestedRust,files:Record<string,string>=fixture.files,read=(path:string)=>files[path]??null;
 const reads=new Map<string,number>();
 const index=testFileCargoTargetManifestsV1(fixture.single,path=>{reads.set(path,(reads.get(path)??0)+1);return read(path);});
 expect(reads.get("p/lib.rs")).toBe(1);
 expect(index.certain.get(fixture.target)).toEqual(fixture.single);
 expect(index.certain.has(fixture.excluded)).toBe(false);
 expect(testFileCargoSelectionV1(fixture.target,read,rules,()=>index.certain.get(fixture.target)??[]).crate).toBe("one");
 const ambiguous=testFileCargoTargetManifestsV1(fixture.ambiguous,read);
 expect(refusal(()=>testFileCargoSelectionV1(fixture.target,read,rules,()=>ambiguous.certain.get(fixture.target)??[]))).toBe("runner.cargo-ambiguous");
});

test("native cfg and literal Rust includes identify owners without inventing conditional or macro paths",()=>{
 const files:Record<string,string>=nativeIncludes.files,read=(path:string)=>files[path]??null,index=testFileCargoTargetManifestsV1(nativeIncludes.single,read);
 for(const file of nativeIncludes.owned)expect(index.certain.get(file),file).toEqual(nativeIncludes.single);
 for(const file of nativeIncludes.excluded)expect(index.certain.has(file),file).toBe(false);
 const ambiguous=testFileCargoTargetManifestsV1(nativeIncludes.ambiguous,read),file="p/leaf.rs";
 expect(refusal(()=>testFileCargoSelectionV1(file,read,rules,()=>ambiguous.certain.get(file)??[]))).toBe("runner.cargo-ambiguous");
});

test("Cargo mirror fallback stays inside the explicitly declared component workspace",()=>{
 const fixture=workspaceFallback,files:Record<string,string>={...fixture.files},read=(path:string)=>files[path]??null;
 const index=testFileCargoTargetManifestsV1([fixture.owner],read),domains:string[]=[];
 expect(index.certain.get(fixture.file)).toEqual([fixture.owner]);
 const siblings=(_manifest:string,domain:string)=>{domains.push(domain);return domain===fixture.workspace?index.certain.get(fixture.file)??[]:[];};
 expect(testFileCargoSelectionV1(fixture.file,read,rules,siblings).crate).toBe("mirror");
 expect(domains).toEqual(["a/editor/tool","a/editor","a"]);
 files["a/editor/tool/Cargo.toml"]=files["a/editor/tool/Cargo.toml"]!.replace("../..","../../..");
 files["Cargo.toml"]="[workspace]\nmembers = []\n";
 domains.length=0;
 expect(refusal(()=>testFileCargoSelectionV1(fixture.file,read,rules,siblings))).toBe("runner.cargo-target");
 expect(domains).not.toContain(".");
});

test("Cargo ownership refuses matches across bounded domains and plausible unknown cfg paths",()=>{
 const files:Record<string,string>=cargoUncertainty.files,read=(path:string)=>files[path]??null,domains:Record<string,string[]>=cargoUncertainty.domains;
 expect(refusal(()=>testFileCargoSelectionV1(cargoUncertainty.test,read,rules,(_manifest,domain)=>domains[domain]??[]))).toBe("runner.cargo-ambiguous");
 const index=testFileCargoTargetManifestsV1(cargoUncertainty.conditional,read),file=cargoUncertainty.unknown;
 expect(index.uncertain.get(file)).toEqual(cargoUncertainty.conditional);
 expect(refusal(()=>testFileCargoSelectionV1(file,read,rules,()=>index.uncertain.get(file)??[]))).toBe("runner.cargo-conditional");
 expect(index.uncertain.get("p/leaf.rs")).toEqual(cargoUncertainty.conditional);
 expect(index.uncertain.has("p/wasm.rs")).toBe(false);
 expect(refusal(()=>testFileCargoSelectionV1("p/unrelated.rs",read,rules,()=>index.uncertain.get("p/unrelated.rs")??[]))).toBe("runner.cargo-target");
 expect(refusal(()=>testFileCargoSelectionV1(cargoUncertainty.test,read,rules,()=>["p/one/Cargo.toml",...cargoUncertainty.conditional]))).toBe("runner.cargo-conditional");
});

test("sibling Cargo targets and ambiguous owners follow the independent TOML inventory",()=>{
 const fixture=corpus.cargoSibling,files=fixture.files as Record<string,string>,read=(path:string)=>files[path]??null;
 const expected=python("cargo-sibling",{rules:corpus.rules,...fixture}) as ({crate:string;target:string|null}|{refusal:string})[];
 for(const [index,row] of fixture.cases.entries()){
  const targets=testFileCargoTargetManifestsV1(row.manifests,read);
  const run=()=>testFileCargoSelectionV1(row.file,read,rules,(_manifest,_domain,file)=>[...(targets.certain.get(file)??[]),...(targets.uncertain.get(file)??[])]);
  const result=expected[index]!;
  if("refusal" in result)expect(refusal(run),row.id).toBe(result.refusal);
  else expect(run(),row.id).toMatchObject(result);
 }
});

test("a Rust file routes to a cargo selection of `repo cargo` and the dry-run plan shows the command",()=>{
 const tables=readTestFileTablesV1(root),read=(path:string)=>fixtureFiles[path]??(()=>{throw Error("missing");})();
 const [route]=routeTestFilesV1(root,["crates/a/🧪️original/🧪️tests/🦀️.rs"],tables,policy as never,"darwin",read,new Map());
 expect(route).toMatchObject({mode:"cargo",runner:"cargo-test",environment:"native",suite:"cargo-test",selection:{crate:"semio-a",kind:"test",target:"original-b"}});
 expect(validateTestFileDocumentV1("Plan",{version:1,files:[route]})).toEqual([]);
 const line=renderTestFilePlanV1({version:1,files:[route!]},"en");
 expect(line).toContain("repo cargo --store=shared --configuration=prototype -- test --manifest-path crates/a/📦️packages/🦀️rust/Cargo.toml -p semio-a --test original-b");
 expect(renderTestFilePlanV1({version:1,files:[route!]},"de")).toContain("führt `repo cargo");
});

test("the rule table of the policy is closed: known runners, environments and extensions, unique rules and exceptions, and a mutated table is refused",()=>{
 expect(testFileDeclarationProblemsV1(policy as never)).toEqual([]);
 expect(readTestFilePolicyV1()).toBe(policy as never);
 const mutations:Record<string,(value:any)=>void>={unknownRunner:value=>{value.rules[0].runner="jest";},badEnvironment:value=>{value.rules[0].environment="native";},configForBun:value=>{value.rules[0].environment="config";},foreignExtension:value=>{value.rules[0].extensions=[".rs"];},duplicateRule:value=>{value.rules.push(value.rules[0]);},duplicateRunner:value=>{value.runners.push(value.runners[0]);},duplicateException:value=>{value.exceptions.push(value.exceptions[0]);},unknownCondition:value=>{value.rules[0].owners=["everybody"];},noExtensions:value=>{value.rules[0].extensions=[];}};
 for(const [name,mutate] of Object.entries(mutations)){
  const copy=JSON.parse(JSON.stringify(policy));mutate(copy);
  expect(validateTestFileDocumentV1("Policy",copy).length>0||testFileDeclarationProblemsV1(copy).length>0,name).toBe(true);
  expect(()=>readTestFilePolicyV1(copy),name).toThrow();
 }
 expect(testFileNeedV1("🧰️framework/x/y_test.go",policy as never)).toEqual({file:"🧰️framework/x/y_test.go",managed:["go"]});
 expect(testFileNeedV1("🧰️framework/x/y.rs",policy as never)).toEqual({file:"🧰️framework/x/y.rs",managed:["rust"]});
 expect(testFileNeedV1("🧰️framework/x/y.ts",policy as never)).toBeUndefined();
});

const skipped=new Set(policy.discovery.skip),isTestSource=(path:string,text:string):boolean=>{
 const parts=path.split("/"),name=parts[parts.length-1]!;
 if(name.endsWith("_test.go"))return true;
 if(name.endsWith(".rs"))return parts.slice(0,-1).some(part=>part==="🧪️tests"||part==="tests");
 return /\.(?:ts|tsx|mts|js|mjs)$/u.test(name)&&testFileImportedRunnerV1(text,policy as never)!=="none";
};
const walk=(directory:string,found:string[]):void=>{
 for(const entry of readdirSync(directory,{withFileTypes:true})){
  if(entry.isSymbolicLink())continue;
  const path=join(directory,entry.name);
  if(entry.isDirectory()){if(!skipped.has(entry.name))walk(path,found);continue;}
  const relativePath=relative(root,path).split(sep).join("/");
  if(/\.(?:ts|tsx|mts|js|mjs)$/u.test(entry.name)||entry.name.endsWith(".rs")||entry.name.endsWith("_test.go")){
   const text=entry.name.endsWith(".rs")||entry.name.endsWith("_test.go")?"":readFileSync(path,"utf8");
   if(isTestSource(relativePath,text))found.push(relativePath);
  }
 }
};

test("every test file of the checkout resolves to exactly one rule, no exception is stale, and the rules agree with the independent Python reading on the whole tree: a new test file needs no edit anywhere",async()=>{
 const found:string[]=[];
 const present=policy.discovery.roots.filter(top=>existsSync(join(root,top)));
 expect(present,"the scan finds the framework tree").toContain("🧰️framework");
 for(const top of present)walk(join(root,top),found);
 expect(found.length,"the scan finds the test files").toBeGreaterThan(present.length===policy.discovery.roots.length?1000:0);
 const owned=new Set<string>();
 for(const table of policy.tables){
  const declared=readProcessTestTableV1(JSON.parse(readFileSync(join(root,table.table),"utf8"))),routed=routeProcessTestFilesV1(discoverProcessTestFilesV1(join(root,table.root)),declared);
  for(const file of routed.keys())owned.add(table.root+"/"+file);
  for(const file of declared.helpers)owned.add(table.root+"/"+file);
 }
 const script=(file:string)=>/\.(?:ts|tsx|mts|js|mjs)$/u.test(file),texts=new Map(found.filter(script).map((file):[string,string]=>[file,readFileSync(join(root,file),"utf8")]));
 const vitestFiles=new Set([...texts].filter(([file,text])=>!owned.has(file)&&testFileImportedRunnerV1(text,policy as never)==="vitest").map(([file])=>file));
 const factsOf=(file:string,config?:"node"|"dom"):TestFileFactsV1=>script(file)?testFileFactsV1(texts.get(file)!,owned.has(file)?"table":config!==undefined&&vitestFiles.has(file)?"config":"nobody",config,policy as never):{imported:"none",owner:"nobody",source:"plain"};
 const problems:string[]=[];
 for(const file of found)for(const config of [undefined,"node","dom"] as const)problems.push(...testFileResolutionProblemsV1(file,factsOf(file,config),{...(policy as never as object),exceptions:config===undefined?policy.exceptions:[]} as never));
 expect(problems.slice(0,20),"test files that match no rule, several rules, or carry a stale exception, whoever owns them").toEqual([]);
 for(const config of [undefined,"dom"] as const){
  const mine=Object.fromEntries(found.map(file=>[file,testFileDeclaredV1(file,factsOf(file,config),policy as never)??null]));
  const theirs=python("tree",{rules:policy,root,files:found,tableOwned:[...owned],configs:config===undefined?{}:Object.fromEntries([...vitestFiles].map(file=>[file,config]))}) as Record<string,{declared:unknown}>;
  const disagree=found.filter(file=>JSON.stringify(theirs[file]?.declared)!==JSON.stringify(mine[file]));
  expect(disagree.slice(0,20),"files whose declaration differs from the independent reading ("+(config??"unowned")+")").toEqual([]);
 }
 const wholeRoots=["🧰️framework",".storybook"];
 for(const row of policy.exceptions)if(wholeRoots.includes(row.file.split("/")[0]!)){expect(existsSync(join(root,row.file)),row.file).toBe(true);expect(found.includes(row.file),row.file+" is a test file").toBe(true);}
 const manifests=new Map<string,string|null>(),named=new Set<string>([policy.native.cargo.manifest,policy.native.go.manifest]),manifest=(path:string):string|null=>{const cached=manifests.get(path);if(cached!==undefined)return cached;const text=existsSync(join(root,path))?readFileSync(join(root,path),"utf8"):null;if(text===null||named.has(path.split("/").pop()!))manifests.set(path,text);return text;};
 const native=found.filter(file=>file.endsWith(".rs")||file.endsWith("_test.go"));
 const uncompiled=policy.native.cargo.uncompiled,whole=present.length===policy.discovery.roots.length;
 const refused=(file:string)=>refusal(()=>file.endsWith(".rs")?testFileCargoSelectionV1(file,manifest,policy as never):testFileGoSelectionV1(file,manifest,policy as never));
 const unmapped=native.filter(file=>!uncompiled.includes(file)&&["runner.cargo-manifest","runner.go-module"].includes(refused(file)??""));
 expect(unmapped.slice(0,20),"Rust and Go test files with no manifest around them (a file several Cargo targets include has manifests and is no fault)").toEqual([]);
 expect(uncompiled.filter(file=>whole&&(!native.includes(file)||refused(file)!=="runner.cargo-manifest")),"declared uncompiled Rust files that are gone or have gained a crate").toEqual([]);
 for(const file of uncompiled.filter(file=>existsSync(join(root,file))).slice(0,3))expect(refusal(()=>routeTestFilesV1(root,[file],readTestFileTablesV1(root),policy as never,process.platform,path=>readFileSync(join(root,path),"utf8"),new Map())),file).toBe("runner.cargo-uncompiled");
},900000);

test("direct native runner vectors agree with the independent Cargo and Go oracle",async()=>{
 const {default:direct}=await import("./🧫️fixtures/direct-native.json");
 const taxonomy=testTaxonomy(root),adapters=testAdapterFilenames(taxonomy);
 expect(taxonomy.testsDirName).toBe(policy.affected.testDirectory);
 expect(python("case-features",{rules:corpus.rules,cases:direct.caseFeatures,collection:taxonomy.testsDirName,adapters:[adapters["🦀️rust"],adapters["🐹️go"]],feature:testFeatureFilename(taxonomy)})).toEqual(direct.caseFeatures.map(row=>row.feature));
 const cases=direct.cargo.filter(row=>!("deferred"in row)||"refusal"in row||"selection"in row);
 for(const row of cases){
  const [expected]=python("cargo",{rules:corpus.rules,files:row.files,moduleOwners:"moduleOwners"in row?row.moduleOwners:{},cases:[row]}) as ReadonlyArray<Record<string,unknown>>;
  if("selection"in row&&row.selection){const {program,...selection}=row.selection;expect(program).toBe("repo");expect<unknown>(selection).toEqual(expected);}
  else expect(expected).toEqual({refusal:row.refusal});
  const read=(path:string)=>(row.files as Record<string,string>)[path]??null;
  const plan=()=>testFileCargoSelectionV1(row.file,read,rules);
  if(expected?.refusal!==undefined)expect(refusal(plan)).toBe(expected.refusal as string);
  else expect(plan()).toMatchObject(expected!);
 }
 const oracle=python("go",{rules:corpus.rules,...corpus.go}) as ReadonlyArray<Record<string,unknown>>;
 expect<unknown>(direct.go.map(row=>{if("refusal"in row&&row.refusal)return{refusal:row.refusal};const {program,...rest}=row;expect(program).toBe("go");return rest;})).toEqual(oracle);
});

test("native table ownership agrees with the suite router and SQLite",()=>{
 const db=new Database(":memory:");
 try{
  const owner=db.query<{role:string},[string,string]>(`
   WITH args(doc,file) AS (VALUES (?,?))
   SELECT CASE WHEN EXISTS (SELECT 1 FROM json_each(doc,'$.helpers') WHERE value=file) THEN 'helper'
    WHEN EXISTS (SELECT 1 FROM json_each(doc,'$.suites') s, json_each(s.value,'$.files') f WHERE f.value=file)
      OR EXISTS (SELECT 1 FROM json_each(doc,'$.suites') s, json_each(s.value,'$.trees') t
        WHERE instr(file,rtrim(t.value,'/')||'/')=1) THEN 'suite' ELSE 'unowned' END AS role FROM args
  `);
  const declared=readTestFileTablesV1(root).values().next().value!;
  const table={...declared,helpers:nativeTable.table.helpers,suites:nativeTable.table.suites.map((suite,index)=>({...declared.suites[0]!,files:[],trees:[],...suite,id:"fixture-"+index}))};
  for(const [file,expected] of nativeTable.cases){
   expect(owner.get(JSON.stringify(nativeTable.table),file!)?.role).toBe(expected);
   const role=table.helpers.includes(file!)?"helper":routeProcessTestFilesV1([file!],table).has(file!)?"suite":"unowned";
   expect(role).toBe(expected);
  }
 }finally{db.close();}
});

test("an unconditional plain path gives the same runner for every source and configuration",()=>{
 for(const row of nativeTable.pathRules){
  const winners=new Set<string|undefined>();
  for(const owner of ["nobody","config"] as const){
   for(const imported of ["none","both","bun-test","vitest"] as const){
    for(const source of ["plain","api","dom","browser"] as const){
     const result=testFileDeclaredV1(row.file,{owner,imported,source,config:"node"},policy as never);
     winners.add(result?.runner==="bun-test"?result.declaration:undefined);
    }
   }
  }
  expect(winners.size===1?[...winners][0]??null:null).toBe(row.rule);
 }
});

test("explicit suites, deepest trees and name filters produce plan rows in declaration order",()=>{
 const {suites,cases}=nativeTable.precedence;
 const defaults=readTestFileTablesV1(root).values().next().value!;
 const table={...defaults,helpers:[],suites:suites.map(suite=>({...defaults.suites[0]!,trees:[],files:[],...suite}))};
 const db=new Database(":memory:");
 try{
  const query=db.query<{id:string},[string,string]>(`
   WITH args(doc,file) AS (VALUES (?,?)), candidates AS (
    SELECT s.key AS ordinal,json_extract(s.value,'$.id') AS id,
      json_extract(s.value,'$.testNamePattern') IS NULL AS full,
      EXISTS(SELECT 1 FROM json_each(s.value,'$.files') WHERE value=file) AS named,
      (SELECT max(length(rtrim(value,'/'))) FROM json_each(s.value,'$.trees') WHERE instr(file,rtrim(value,'/')||'/')=1) AS depth
    FROM args,json_each(doc) s
   ) SELECT id FROM candidates WHERE named OR (
    NOT EXISTS(SELECT 1 FROM candidates WHERE full AND named)
    AND depth=(SELECT max(depth) FROM candidates)
   ) ORDER BY ordinal
  `);
  for(const {file,owners:expected} of cases){
   const chosen=routeProcessTestFilesV1([file],table).get(file)??[];
   expect(table.suites.filter(suite=>chosen.includes(suite)).map(suite=>suite.id),file).toEqual(expected);
   expect(query.all(JSON.stringify(suites),file).map(row=>row.id),file).toEqual(expected);
  }
 }finally{db.close();}
});

test("suite Python follows the tool protocol through relative test helper imports",()=>{
 const files:Record<string,string>=nativeTable.suiteTools.files;
 const independent=python("suite-tools",{...nativeTable.suiteTools,rules:toolProtocol.usage});
 expect(independent).toEqual(nativeTable.suiteTools.cases.map(row=>row.python));
 for(const {file,python} of nativeTable.suiteTools.cases){
  const found=testToolsUsedByFilesV1([join(root,file)],path=>files[relative(root,path).split(sep).join("/")]??null);
  expect(found.includes("python"),file).toBe(python);
 }
});


test("feature-gated test roots and their included modules are conditional owners",()=>{
 const files:Record<string,string>=singleMember.files,read=(path:string)=>files[path]??null;
 const index=testFileCargoTargetManifestsV1(["member/Cargo.toml"],read);
 for(const row of singleMember.cases.filter(row=>row.refusal==="runner.cargo-conditional")){
  expect(refusal(()=>testFileCargoSelectionV1(row.file,read,rules))).toBe(row.refusal);
  expect(index.uncertain.get(row.file)).toEqual(["member/Cargo.toml"]);
  expect(index.certain.has(row.file)).toBe(false);
 }
});
