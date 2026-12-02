import {posix as unix} from "node:path";
import {inspectRustModuleGraphFacts} from "../../../🔍️discovery/🌐️rust-module-graph/🟦️.ts";
import {parseRustSourceTree} from "../../../🏗️authoring/📦️crate-tree/🌳️module-tree/🟦️.ts";
import {refuseTestFileV1} from "../📖️texts/🟦️.ts";
import type {TestFilePolicyV1} from "../🟦️.ts";

/** 🏷️ The runners a test file can be declared under.
 * @see ../🧬️schema/🔣️.json */
export type TestFileRunnerIdV1=TestFilePolicyV1["runners"][number]["id"];
/** 🌍️ The environment a declared test file runs in: Node, a DOM, a browser or the machine itself. A Bun test file is `node`, always, because Bun has no DOM; a Vitest file runs in the environment of the declared Vitest config that includes it (jsdom and happy-dom are `dom`, a browser provider is `browser`, any other is `node`); where no config includes it, its source decides (see `testFileSourceKindV1`): an unowned `node` Vitest file runs under Bun, which resolves Vitest imports, an unowned `dom` or `browser` one is refused because only a config can provide that environment (H191, decided by evidence on workers).
 * @see ../🧬️schema/🔣️.json */
export type TestFileEnvironmentV1=TestFilePolicyV1["runners"][number]["environments"][number];
/** 🧰️ The tools a declaration needs before its files can run, the vocabulary of the per-file needs. */
export type TestFileDeclaredNeedsV1=Readonly<{managed?:readonly string[];system?:readonly string[];conditions?:readonly string[]}>;
/** 📌️ What a test file is declared as: the runner, its environment, the rule that says so and the needs of the rule and of its runner. */
export type TestFileDeclaredV1=Readonly<{runner:TestFileRunnerIdV1;environment:TestFileEnvironmentV1;declaration:string;needs:TestFileDeclaredNeedsV1}>;
/** 👥️ Who runs a file before any rule is asked: a suite table that routes it, a declared Vitest config that includes it, or nobody. */
export type TestFileOwnerV1="table"|"config"|"nobody";
/** 🔍️ What a source says about the DOM it needs: a browser provider, a DOM, or nothing. */
export type TestFileSourceKindV1="browser"|"dom"|"api"|"plain";
/** 🧾️ The facts a rule reads about a test file besides its path: the runner its source imports a test API from, who owns it, the environment of the owning config and what its source needs. */
export type TestFileFactsV1=Readonly<{imported:TestFileRunnerIdV1|"both"|"none";owner:TestFileOwnerV1;config?:TestFileEnvironmentV1;source:TestFileSourceKindV1}>;
/** 📏️ One rule of the declaration: every condition it names must hold, a condition it leaves out holds always.
 * @see ../🧬️schema/🔣️.json */
export type TestFileRuleV1=Readonly<{id:string;runner:TestFileRunnerIdV1;environment:TestFileEnvironmentV1|"config";extensions:readonly string[];imports?:readonly string[];owners?:readonly string[];sources?:readonly string[];under?:readonly string[];outside?:readonly string[];needs?:TestFileDeclaredNeedsV1}>;
/** 🦀️ The smallest cargo selection of a Rust test file: the crate, the test target (an integration target the manifest declares, else the library's tests) and the arguments of `repo cargo`. */
export type TestFileCargoSelectionV1=Readonly<{crate:string;kind:"test"|"lib";target:string|null;manifest:string;program:"repo";arguments:readonly string[]}>;
/** 🐹️ The smallest go selection of a Go test file: the directory of the module that holds it (where `go` runs) and the arguments that test the package of the file. */
export type TestFileGoSelectionV1=Readonly<{directory:string;manifest:string;program:"go";arguments:readonly string[]}>;
/** 🎯️ The selection a native runner executes. */
export type TestFileSelectionV1=TestFileCargoSelectionV1|TestFileGoSelectionV1;

type Rules=Pick<TestFilePolicyV1,"runners">&Readonly<{rules:readonly TestFileRuleV1[];exceptions:readonly Readonly<{file:string;environment:TestFileEnvironmentV1}>[]}>;
type Sources=Readonly<{browser:readonly string[];dom:readonly string[];api:string;globals:string;guard:string}>;

const cache=new Map<string,RegExp>();
const compiled=(patterns:readonly string[]):RegExp=>{const key=patterns.join("\0");let found=cache.get(key);if(found===undefined){found=new RegExp(patterns.join("|"),"u");cache.set(key,found);}return found;};
const extensionOf=(file:string):string=>{const base=unix.basename(file),cut=base.lastIndexOf(".");return cut<0?"":base.slice(cut);};
const covers=(path:string,file:string):boolean=>file===path||file.startsWith(path+"/");
const merge=(...needs:readonly (TestFileDeclaredNeedsV1|undefined)[]):TestFileDeclaredNeedsV1=>{
 const union=(key:"managed"|"system"|"conditions")=>[...new Set(needs.flatMap(row=>row?.[key]??[]))];
 return Object.freeze(Object.fromEntries((["managed","system","conditions"] as const).map(key=>[key,union(key)] as const).filter(([,ids])=>ids.length>0)));
};
const neutral:TestFileFactsV1=Object.freeze({imported:"none",owner:"nobody",source:"plain"});

/** 🔬️ What a scan of a source reads: the code (comments and the text of strings and templates removed, the code of a template substitution kept), the text of its comments and its static import statements (`import … from "x"`, `import "x"`) as written. A string, a template or a comment that merely contains the words of an import is none of them. */
export type TestFileScanV1=Readonly<{code:string;comments:readonly string[];imports:readonly string[]}>;

const identifier=/[\w$]/u;

/** ✂️ Scans a source once and tells code, comments and real import statements apart, so that no rule reads a fixture string or a comment as an import or as DOM code. */
export function testFileScanV1(text:string):TestFileScanV1{
 const out:string[]=[],comments:string[]=[],imports:string[]=[],length=text.length;
 let at=0;
 const skip=(from:number):number=>{
  let at=from;
  for(;;){
   while(at<length&&/\s/u.test(text[at]!))at++;
   if(text.startsWith("/*",at)){const end=text.indexOf("*/",at+2);at=end<0?length:end+2;}
   else if(text.startsWith("//",at)){const end=text.indexOf("\n",at);at=end<0?length:end;}
   else return at;
  }
 };
 const statement=(from:number):string|undefined=>{
  let head=skip(from+6);
  if(text[head]==="("||text[head]===".")return undefined;
  while(head<length&&text[head]!=="\""&&text[head]!=="'"&&text[head]!==";"&&text[head]!=="`"){const next=skip(head);head=next>head?next:head+1;}
  const quote=text[head];
  if(quote!=="\""&&quote!=="'")return undefined;
  let end=head+1;
  while(end<length&&text[end]!==quote&&text[end]!=="\n")end+=text[end]==="\\"?2:1;
  return text[end]===quote?text.slice(from,end+1):undefined;
 };
 while(at<length){
  const char=text[at]!;
  if(text.startsWith("//",at)){const end=text.indexOf("\n",at);comments.push(text.slice(at,end<0?length:end));at=end<0?length:end;}
  else if(text.startsWith("/*",at)){const end=text.indexOf("*/",at+2);comments.push(text.slice(at,end<0?length:end+2));at=end<0?length:end+2;}
  else if(char==="\""||char==="'"){let end=at+1;while(end<length&&text[end]!==char&&text[end]!=="\n")end+=text[end]==="\\"?2:1;out.push(char+char);at=end+1;}
  else if(char==="`"){
   let end=at+1;const body:string[]=[];
   while(end<length&&text[end]!=="`"){
    if(text[end]==="\\"){end+=2;continue;}
    if(text.startsWith("${",end)){let depth=1,close=end+2;while(close<length&&depth>0){if(text[close]==="{")depth++;if(text[close]==="}")depth--;close++;}body.push(" "+text.slice(end+2,close-1)+" ");end=close;continue;}
    end++;
   }
   out.push("``"+body.join(""));at=end+1;
  }
  else{
   if(char==="i"&&text.startsWith("import",at)&&!identifier.test(text[at-1]??" ")&&text[at-1]!=="."&&!identifier.test(text[at+6]??" ")){const found=statement(at);if(found!==undefined)imports.push(found);}
   out.push(char);at++;
  }
 }
 return Object.freeze({code:out.join(""),comments:Object.freeze(comments),imports:Object.freeze(imports)});
}

/** ✂️ Removes comments and the text of strings and templates from a source (the code of a template substitution stays), so that only code is read for the DOM globals it uses. */
export function testFileCodeV1(text:string):string{return testFileScanV1(text).code;}

/** 🔬️ Reads what the source of a Vitest file needs: `browser` when it declares a browser provider, `dom` when it declares a DOM environment, imports a testing library, jsdom or happy-dom (the patterns read its comments, its import statements and its code, never the text of a string), or its code (comments and string text removed, `typeof` guards removed) uses a DOM-only global, `api` when its code uses Vitest-only API Bun does not run (no rule takes such a file unowned, so it is refused instead of failing under Bun), `plain` otherwise. The only judge of an unowned Vitest file.
 * @see ../🔣️.json */
export function testFileSourceKindV1(text:string,sources:Sources):TestFileSourceKindV1{
 const scan=testFileScanV1(text),read=[...scan.comments,...scan.imports,scan.code].join("\n");
 if(compiled(sources.browser).test(read))return "browser";
 if(compiled(sources.dom).test(read))return "dom";
 if(new RegExp(sources.globals,"u").test(scan.code.replace(new RegExp(sources.guard,"gu"),"")))return "dom";
 return new RegExp(sources.api,"u").test(scan.code)?"api":"plain";
}

/** 🔎️ Names the runner a source imports a test API from: a real import statement of the source (never a string, a template or a comment that spells one) that one of the import patterns of its runner row matches; the literal `markers` of the row only skip the pattern for a source that cannot match. `both` when it imports two runners and `none` for any other source. */
export function testFileImportedRunnerV1(text:string,rules:Pick<TestFilePolicyV1,"runners">):TestFileRunnerIdV1|"both"|"none"{
 const statements=testFileScanV1(text).imports.join(";\n");
 const found=rules.runners.filter(runner=>runner.imports.length>0&&((runner as {markers?:readonly string[]}).markers??[""]).some(marker=>statements.includes(marker))&&compiled(runner.imports).test(statements));
 return found.length===0?"none":found.length===1?found[0]!.id:"both";
}

/** 🧾️ Reads the facts of a test file from its source, its owner and the environment of the config that owns it. */
export function testFileFactsV1(text:string,owner:TestFileOwnerV1,config:TestFileEnvironmentV1|undefined,rules:Pick<TestFilePolicyV1,"runners"|"sources">):TestFileFactsV1{
 const imported=testFileImportedRunnerV1(text,rules);
 return Object.freeze({imported,owner,...config===undefined?{}:{config},source:imported==="vitest"&&owner==="nobody"?testFileSourceKindV1(text,rules.sources):"plain"});
}

/** 📍️ Lists the rules a test file matches: the rule's extensions take the file's extension, its imports, owners and sources hold the facts, the file lies under one of its `under` paths and under none of its `outside` paths. A declared file matches exactly one. */
export function testFileRulesV1(file:string,facts:TestFileFactsV1,rules:Pick<Rules,"rules">):readonly TestFileRuleV1[]{
 const extension=extensionOf(file);
 return Object.freeze(rules.rules.filter(rule=>rule.extensions.includes(extension)&&(rule.imports===undefined||rule.imports.includes(facts.imported))&&(rule.owners===undefined||rule.owners.includes(facts.owner))&&(rule.sources===undefined||rule.sources.includes(facts.source))&&(rule.under===undefined||rule.under.some(path=>covers(path,file)))&&(rule.outside===undefined||!rule.outside.some(path=>covers(path,file)))));
}

/** 📌️ Derives what a test file is declared as from its path and facts: the one rule it matches gives runner and environment (`config`: the environment of the owning config), the exception of the file, when it has one, replaces the environment; a file that matches no rule or several is `undefined`. The needs are those of the runner and of the rule. A pure function: a file created a second ago resolves like any other.
 * @see ../🔣️.json */
export function testFileDeclaredV1(file:string,facts:TestFileFactsV1,rules:Rules):TestFileDeclaredV1|undefined{
 const matched=testFileRulesV1(file,facts,rules);
 if(matched.length!==1)return undefined;
 const rule=matched[0]!,runner=rules.runners.find(candidate=>candidate.id===rule.runner)!,exception=rules.exceptions.find(row=>row.file===file),environment=exception?.environment??(rule.environment==="config"?facts.config:rule.environment);
 if(environment===undefined)return undefined;
 return Object.freeze({runner:runner.id,environment,declaration:rule.id,needs:merge(runner.needs,rule.needs)});
}

/** 🚫️ Reads the declaration of a file or refuses with the typed bilingual fault that names the policy to edit and what the file imports and who owns it. */
export function testFileDeclaredOrRefuseV1(file:string,facts:TestFileFactsV1,rules:Rules&Pick<TestFilePolicyV1,"home">):TestFileDeclaredV1{
 const declared=testFileDeclaredV1(file,facts,rules);
 if(declared===undefined)throw refuseTestFileV1("invalid","runner.undeclared",{file,table:rules.home,imported:facts.imported,owner:facts.owner});
 return declared;
}

/** 🧮️ Derives the declaration of a file from its path alone, for what needs no source (native test files and ticket tests): the needs of a file before its facts are read. */
export function testFileDeclaredByPathV1(file:string,rules:Rules):TestFileDeclaredV1|undefined{return testFileDeclaredV1(file,neutral,rules);}

/** ⚖️ Checks the rules of a policy and returns the problems of the table itself: unique rule ids, a known runner, an environment that runner has (`config` only for a Vitest rule), known extensions, and one exception per file. */
export function testFileDeclarationProblemsV1(rules:Rules):readonly string[]{
 const problems:string[]=[],ids=new Set<string>(),seen=new Set<string>(),excepted=new Set<string>();
 for(const runner of rules.runners){if(ids.has(runner.id))problems.push("runner declared twice: "+runner.id);ids.add(runner.id);}
 for(const rule of rules.rules){
  if(seen.has(rule.id))problems.push("rule declared twice: "+rule.id);
  seen.add(rule.id);
  const runner=rules.runners.find(candidate=>candidate.id===rule.runner);
  if(runner===undefined){problems.push(rule.id+": unknown runner "+rule.runner);continue;}
  if(rule.environment==="config"?runner.id!=="vitest":!(runner.environments as readonly string[]).includes(rule.environment))problems.push(rule.id+": runner "+runner.id+" has no environment "+rule.environment);
  for(const extension of rule.extensions)if(!(runner.extensions as readonly string[]).includes(extension))problems.push(rule.id+": runner "+runner.id+" takes no extension "+extension);
 }
 for(const row of rules.exceptions){if(excepted.has(row.file))problems.push(row.file+": excepted twice");excepted.add(row.file);}
 return Object.freeze(problems);
}

/** 🔦️ Checks one test file against the rules and returns what is wrong with it, empty when it is declared: the number of rules it matches (exactly one), and, for a file with an exception, that the exception really deviates from the rule and names an environment of the runner. */
export function testFileResolutionProblemsV1(file:string,facts:TestFileFactsV1,rules:Rules):readonly string[]{
 const matched=testFileRulesV1(file,facts,rules),problems:string[]=[];
 if(matched.length!==1)return Object.freeze([file+": "+matched.length+" rules match ("+matched.map(rule=>rule.id).join(", ")+"), imports "+facts.imported+", owner "+facts.owner]);
 const exception=rules.exceptions.find(row=>row.file===file);
 if(exception!==undefined){
  const rule=matched[0]!,runner=rules.runners.find(candidate=>candidate.id===rule.runner)!,own=rule.environment==="config"?facts.config:rule.environment;
  if(exception.environment===own)problems.push(file+": the exception does not deviate from rule "+rule.id);
  if(!(runner.environments as readonly string[]).includes(exception.environment))problems.push(file+": runner "+runner.id+" has no environment "+exception.environment);
 }
 return Object.freeze(problems);
}

const section=(text:string,header:string):readonly (Readonly<Record<string,string>>)[]=>{
 const rows:Record<string,string>[]=[];
 let current:Record<string,string>|undefined;
 for(const line of text.split(/\r?\n/u)){
  const trimmed=line.trim();
  if(trimmed.startsWith("[")){current=trimmed===header?{}:undefined;if(current!==undefined)rows.push(current);continue;}
  const pair=/^([A-Za-z0-9_-]+)\s*=\s*"((?:[^"\\]|\\.)*)"\s*(?:#.*)?$/u.exec(trimmed);
  if(current!==undefined&&pair!==null)current[pair[1]!]=pair[2]!;
 }
 return rows;
};

const libraryTestModules=(manifest:string,text:string,read:(path:string)=>string|null):readonly string[]=>{
 const path=section(text,"[lib]")[0]?.path;
 if(path===undefined||/^\s*test\s*=\s*false\s*(?:#.*)?$/mu.test(text.split(/^\s*\[lib\]\s*$/mu)[1]?.split(/^\s*\[/mu)[0]??""))return [];
 const root=unix.normalize(unix.join(unix.dirname(manifest),path)),source=read(root);
 if(source===null||!source.includes("test")||!source.includes("path"))return [];
 return parseRustSourceTree(source).modules.filter(module=>!module.inline&&module.pathAttribute!==null&&module.attributeTexts.some(attribute=>/^cfg\s*\(\s*test\s*\)$/u.test(attribute))&&!module.attributeTexts.some(attribute=>/^cfg(?:_attr)?\s*\(/u.test(attribute)&&!/^cfg\s*\(\s*test\s*\)$/u.test(attribute))).map(module=>unix.normalize(unix.join(unix.dirname(root),module.pathAttribute!)));
};

/** 📇️ Indexes explicit Cargo test roots, direct modules and test-only library modules to their declaring manifests. */
export function testFileCargoTargetManifestsV1(manifests:readonly string[],read:(path:string)=>string|null):ReadonlyMap<string,readonly string[]>{
 const index=new Map<string,Set<string>>(),add=(file:string,manifest:string)=>{let owners=index.get(file);if(owners===undefined){owners=new Set();index.set(file,owners);}owners.add(manifest);};
 for(const manifest of manifests){
  const text=read(manifest);if(text===null)continue;
  const lib=section(text,"[lib]")[0]?.path;
  if(lib!==undefined){
   const root=unix.normalize(unix.join(unix.dirname(manifest),lib)),source=read(root);
   if(source!==null&&source.includes("test")&&source.includes("path")){
    const headers=[...source.matchAll(/#\s*\[\s*path\s*=/gu)];
    const paths=[...source.matchAll(/#\s*\[\s*path\s*=\s*"([^"\\]*)"\s*\]/gu)];
    for(const path of paths)add(unix.normalize(unix.join(unix.dirname(root),path[1]!)),manifest);
    if(paths.length<headers.length)add("\0",manifest);
   }
  }
  for(const test of section(text,"[[test]]")){
   if(test.path===undefined||test.name===undefined)continue;
   const root=unix.normalize(unix.join(unix.dirname(manifest),test.path));add(root,manifest);
   const source=read(root);if(source===null)continue;
   for(const module of inspectRustModuleGraphFacts(source).modules)if(module.modulePath.length===1&&!module.inline&&!module.conditional&&!module.unresolved&&module.pathTarget!==null)add(unix.normalize(unix.join(unix.dirname(root),module.pathTarget)),manifest);
  }
 }
 return new Map([...index].map(([file,owners])=>[file,[...owners]] as const));
}

/** 🗺️ Maps a Rust test file to a declared integration root or its literal direct path module, otherwise to the nearest library. Ambiguous module owners are refused. */
export function testFileCargoSelectionV1(file:string,read:(path:string)=>string|null,rules:Pick<TestFilePolicyV1,"native">,siblings:(manifest:string,domain:string,file:string)=>readonly string[]=()=>[]):TestFileCargoSelectionV1{
 let nearest:{manifest:string;crate:string;domain:string}|undefined;
 const included:TestFileCargoSelectionV1[]=[],direct:TestFileCargoSelectionV1[]=[],seen=new Set<string>(),domains:string[]=[];
 const inspect=(manifest:string,text:string,crate:string)=>{
  if(seen.has(manifest))return;
  seen.add(manifest);
  const candidate=unix.dirname(manifest);
  if(libraryTestModules(manifest,text,read).includes(file))included.push(Object.freeze({crate,kind:"lib",target:null,manifest,program:"repo",arguments:Object.freeze([...rules.native.cargo.arguments,"test","-p",crate,"--lib"])}));
  for(const test of section(text,"[[test]]")){
   if(test.path===undefined||test.name===undefined)continue;
   const root=unix.normalize(unix.join(candidate,test.path));
   const selection:TestFileCargoSelectionV1=Object.freeze({crate,kind:"test",target:test.name,manifest,program:"repo",arguments:Object.freeze([...rules.native.cargo.arguments,"test","-p",crate,"--test",test.name])});
   if(root===file){direct.push(selection);continue;}
   const source=read(root);
   if(source!==null&&inspectRustModuleGraphFacts(source).modules.some(module=>module.modulePath.length===1&&!module.inline&&!module.conditional&&!module.unresolved&&module.pathTarget!==null&&unix.normalize(unix.join(unix.dirname(root),module.pathTarget))===file))included.push(selection);
  }
 };
 for(let directory=unix.dirname(file);;directory=unix.dirname(directory)){
  for(const candidate of rules.native.cargo.manifestLocations.map(location=>location==="."?directory:unix.join(directory,location))){
   const manifest=unix.join(candidate,rules.native.cargo.manifest),text=read(manifest);
   if(text===null)continue;
   const crate=section(text,"[package]")[0]?.name;
   if(crate===undefined)continue;
   if(!domains.includes(directory))domains.push(directory);
   nearest??={manifest,crate,domain:directory};
   inspect(manifest,text,crate);
  }
  if(directory==="."||directory==="/")break;
 }
 if(nearest!==undefined)for(const domain of domains.slice(0,2)){
  for(const manifest of siblings(nearest.manifest,domain,file)){const text=read(manifest),crate=text===null?undefined:section(text,"[package]")[0]?.name;if(text!==null&&crate!==undefined)inspect(manifest,text,crate);}
  if(direct.length+included.length>0)break;
 }
 const matches=[...direct,...included];
 if(matches.length>1)throw refuseTestFileV1("invalid","runner.cargo-ambiguous",{file,targets:matches.map(row=>row.crate+":"+row.target).join(", ")});
 if(matches.length===1)return matches[0]!;
 if(nearest===undefined)throw refuseTestFileV1("invalid","runner.cargo-manifest",{file});
 return Object.freeze({crate:nearest.crate,kind:"lib",target:null,manifest:nearest.manifest,program:"repo",arguments:Object.freeze([...rules.native.cargo.arguments,"test","-p",nearest.crate,"--lib"])});
}

/** 🧩️ Maps a Go test file to the test of its package: walking up from the file to the nearest directory with a module manifest, `go` runs there and tests the package directory of the file relative to it; a file with no module around it is refused. */
export function testFileGoSelectionV1(file:string,read:(path:string)=>string|null,rules:Pick<TestFilePolicyV1,"native">):TestFileGoSelectionV1{
 const packageDirectory=unix.dirname(file);
 for(let directory=packageDirectory;;directory=unix.dirname(directory)){
  const manifest=unix.join(directory,rules.native.go.manifest);
  if(read(manifest)!==null){
   const inside=unix.relative(directory,packageDirectory);
   return Object.freeze({directory,manifest,program:"go",arguments:Object.freeze(["test",inside===""?".":"./"+inside])});
  }
  if(directory==="."||directory==="/")break;
 }
 throw refuseTestFileV1("invalid","runner.go-module",{file});
}

/** 🔢️ Adds up the counts of every `test result:` line cargo prints, one per test target. */
export function testFileCargoCountsV1(output:string):Readonly<{pass:number;fail:number}>|undefined{
 let pass=0,fail=0,found=false;
 for(const match of output.matchAll(/^test result: \w+\. (\d+) passed; (\d+) failed;/gmu)){found=true;pass+=Number(match[1]);fail+=Number(match[2]);}
 return found?Object.freeze({pass,fail}):undefined;
}
