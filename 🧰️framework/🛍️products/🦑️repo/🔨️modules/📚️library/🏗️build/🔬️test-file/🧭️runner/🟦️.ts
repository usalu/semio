import {posix as unix} from "node:path";
import {rustStringValue,rustTokens} from "../../../../../../../🔨️modules/📚️compiler/📖️syntax/🦀️rust/📦️packages/🟦️typescript/🟦️.ts";
import {runtimeParseTomlV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import {cfgImpliesTest,parseRustSourceTree} from "../../../🏗️authoring/📦️crate-tree/🌳️module-tree/🟦️.ts";
import {refuseTestFileV1} from "../📖️texts/🟦️.ts";
import type {TestFilePolicyV1} from "../🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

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
 const markers=(runner:TestFilePolicyV1["runners"][number])=>(runner as {markers?:readonly string[]}).markers??[""];
 const candidates=rules.runners.filter(runner=>runner.imports.length&&markers(runner).some(marker=>text.includes(marker)||marker.includes(";")||marker.includes("\n")));
 if(!candidates.length)return "none";
 const statements=testFileScanV1(text).imports.join(";\n");
 const found=candidates.filter(runner=>markers(runner).some(marker=>statements.includes(marker))&&compiled(runner.imports).test(statements));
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

type CargoManifest=Readonly<{package?:{name?:unknown;autotests?:unknown;autolib?:boolean;edition?:string|{workspace?:boolean};workspace?:string};workspace?:{package?:{edition?:string}};lib?:{path?:unknown;test?:unknown};test?:unknown}>;
const cargoManifest=(text:string):CargoManifest=>{
 try{return runtimeParseTomlV1(text) as CargoManifest;}catch{return {};}
};

const conventionalTestName=(file:string):string|undefined=>/^tests\/(?:([^/]+)\.rs|([^/]+)\/main\.rs)$/u.exec(file)?.slice(1).find(name=>name!==undefined);
const modernEdition=(directory:string,doc:CargoManifest,read:(path:string)=>string|null):boolean=>{
 const edition=doc.package?.edition;
 if(typeof edition==="string")return ["2018","2021","2024"].includes(edition);
 if(edition?.workspace!==true)return false;
 const explicit=typeof doc.package?.workspace==="string"?doc.package.workspace:undefined;
 for(let at=explicit===undefined?directory:unix.normalize(unix.join(directory,explicit));at!==".."&&!at.startsWith("../");at=unix.dirname(at)){
  const contents=read(unix.join(at,"Cargo.toml")),workspace=contents===null?undefined:cargoManifest(contents).workspace;
  if(workspace!==undefined)return ["2018","2021","2024"].includes(workspace.package?.edition??"");
  if(explicit!==undefined||at==="."||at==="/")break;
 }
 return false;
};
const conventionalTestRoot=(directory:string,name:string,read:(path:string)=>string|null):string|undefined=>{
 const roots=[unix.join(directory,"tests",name+".rs"),unix.join(directory,"tests",name,"main.rs")].filter(path=>read(path)!==null);
 return roots.length===1?roots[0]:undefined;
};
const cargoTestRoots=(directory:string,doc:CargoManifest,read:(path:string)=>string|null,file?:string):readonly {name:string;root:string;conditional:boolean}[]=>{
 const declared:Array<{name:string;path?:unknown;"required-features"?:unknown}>=Array.isArray(doc.test)?doc.test.filter(row=>typeof row?.name==="string"):[];
 const roots=declared.flatMap(({name,path,"required-features":features})=>{
  const root=typeof path==="string"?unix.normalize(unix.join(directory,path)):conventionalTestRoot(directory,name,read);
  return root===undefined?[]:[{name,root,conditional:Array.isArray(features)&&features.length>0}];
 });
 if(file!==undefined){
  const implicit=conventionalTestName(unix.relative(directory,file));
  if(implicit!==undefined&&!implicit.startsWith(".")&&!declared.some(row=>row.name===implicit)&&!roots.some(row=>row.root===file)
   &&(doc.package?.autotests===true||doc.package?.autotests===undefined&&(declared.length===0||modernEdition(directory,doc,read)))
   &&conventionalTestRoot(directory,implicit,read)===file)roots.push({name:implicit,root:file,conditional:false});
 }
 return roots;
};

type RustTree=ReturnType<typeof parseRustSourceTree>;
type CargoModulePaths=Readonly<{certain:readonly string[];uncertain:readonly string[]}>;
/** 📇️ Exact Cargo owners separated by whether their native conditions are proven. */
export type TestFileCargoIndexV1=Readonly<{certain:ReadonlyMap<string,readonly string[]>;uncertain:ReadonlyMap<string,readonly string[]>}>;
const nativeCfg=(attribute:string):boolean|null=>{
 const tokens=rustTokens(attribute);let at=0;
 const take=(text:string)=>tokens[at]?.text===text?(at++,true):false;
 const predicate=():boolean|null=>{
  const name=tokens[at++]?.text;
  if(name==="test")return true;
  if(name==="target_arch"&&take("=")){const value=rustStringValue(tokens[at++]);return value==="wasm32"?false:null;}
  if((name==="all"||name==="any"||name==="not")&&take("(")){
   const values:(boolean|null)[]=[];
   while(at<tokens.length&&tokens[at]?.text!==")"){values.push(predicate());if(!take(","))break;}
   if(!take(")"))return null;
   if(name==="not")return values.length===1&&values[0]!==null?!values[0]:null;
   if(name==="all")return values.includes(false)?false:values.includes(null)?null:true;
   return values.includes(true)?true:values.includes(null)?null:false;
  }
  if(take("="))at++;
  return null;
 };
 if(!take("cfg")||!take("("))return null;
 const result=predicate();return take(")")&&at===tokens.length?result:null;
};
const cargoModuleResolver=(read:(path:string)=>string|null)=>{
 const parsed=new Map<string,RustTree|null>();
 const tree=(file:string,targeted:boolean,observed?:string):RustTree|null=>{const key=file+"\0"+targeted;if(parsed.has(key))return parsed.get(key)!;const source=observed??read(file),value=source===null||(!source.includes("include")&&(!source.includes("mod")||(!targeted&&!source.includes("path"))))?null:parseRustSourceTree(source);parsed.set(key,value);return value;};
 return (root:string,testRoot:boolean,requested?:string,rootSource?:string):CargoModulePaths=>{
  const targets={certain:new Set<string>(),uncertain:new Set<string>()},visited=new Set<string>();
  const certainty=(attributes:readonly string[]):boolean|null=>{const values=attributes.filter(attribute=>/^cfg(?:_attr)?\s*\(/u.test(attribute)).map(nativeCfg);return values.includes(false)?false:values.includes(null)?null:true;};
  const visitFile=(file:string,inTest:boolean,uncertain:boolean,depth:number,ancestors:ReadonlySet<string>,moduleBase=unix.dirname(file))=>{
   if(ancestors.has(file))return;
   const key=file+"\0"+inTest+"\0"+uncertain+"\0"+moduleBase;if(visited.has(key))return;
   if(depth>32||visited.size>=256)throw refuseBuildV1("invalid","test-file.rust-test-module-traversal-limit-exceeded",{root:String(root)});
   visited.add(key);
   const observed=depth===0?rootSource:undefined,selected=file===requested;
   const source=selected?(observed??read(file)):undefined;
   if(source===null)return;
   const parsed=source===undefined?tree(file,requested!==undefined&&(moduleBase==="."||covers(moduleBase,requested)),observed):parseRustSourceTree(source);
   if(parsed===null)return;
   if(selected){
    const conditions=[
     ...parsed.modules.filter(module=>module.conditionalTest).map(module=>certainty(module.attributeTexts)),
     ...parsed.items.filter(item=>item.kind==="fn"&&item.attributeTexts.some(attribute=>attribute.trim()==="test")).map(item=>certainty(item.attributeTexts)),
    ];
    if(conditions.includes(true))targets[uncertain?"uncertain":"certain"].add(file);
    else if(conditions.includes(null))targets.uncertain.add(file);
   }
   const next=new Set(ancestors);next.add(file);visitBody(parsed.modules,parsed.items,parsed.source,unix.dirname(file),unix.dirname(file),moduleBase,inTest,uncertain,depth,next);
  };
  const visitBody=(modules:RustTree["modules"],items:RustTree["items"],source:string,base:string,sourceDir:string,moduleBase:string,inTest:boolean,uncertain:boolean,depth:number,ancestors:ReadonlySet<string>)=>{
   if(depth>32)throw refuseBuildV1("invalid","test-file.rust-test-module-traversal-limit-exceeded",{root:String(root)});
   for(const module of modules){
    const condition=certainty(module.attributeTexts);if(condition===false)continue;
    const testing=inTest||module.conditionalTest,maybe=uncertain||condition===null,path=module.pathAttribute;
    if(module.inline){if(path!==null&&(unix.isAbsolute(path)||path.includes("\\")))continue;visitBody(module.children,module.items,source,unix.normalize(unix.join(base,path??module.name)),sourceDir,unix.normalize(unix.join(moduleBase,path??module.name)),testing,maybe,depth+1,ancestors);continue;}
    if(path===null){
     if(requested===undefined)continue;
     const nested=unix.join(moduleBase,module.name),flat=nested+".rs",directory=unix.join(nested,"mod.rs");
     if(requested!==flat&&!covers(nested,requested))continue;
     const roots=[flat,directory].filter(candidate=>read(candidate)!==null);if(roots.length!==1)continue;
     const target=roots[0]!;
     if(target===requested)targets[maybe?"uncertain":"certain"].add(target);
     else visitFile(target,testing,maybe,depth+1,ancestors,nested);
     continue;
    }
    if(unix.isAbsolute(path)||path.includes("\\"))continue;
    const target=unix.normalize(unix.join(base,path));if(target===".."||target.startsWith("../"))continue;
    if(testing||maybe)targets[maybe?"uncertain":"certain"].add(target);visitFile(target,testing,maybe,depth+1,ancestors);
   }
   for(const item of items){
    if(item.kind!=="other")continue;const condition=certainty(item.attributeTexts);if(condition===false)continue;
    const tokens=rustTokens(source.slice(item.declStart,item.end));
    if(tokens.length!==5&&tokens.length!==6)continue;
    if(tokens[0]?.text!=="include"||tokens[1]?.text!=="!"||tokens[2]?.text!=="("||tokens[4]?.text!==")"||(tokens.length===6&&tokens[5]?.text!==";"))continue;
    const path=rustStringValue(tokens[3]);if(tokens[3]?.text.startsWith("b")||path===null||unix.isAbsolute(path)||path.includes("\\"))continue;
    const target=unix.normalize(unix.join(sourceDir,path));if(target===".."||target.startsWith("../"))continue;
    const testing=inTest||item.attributeTexts.some(cfgImpliesTest),maybe=uncertain||condition===null;
    if(testing||maybe)targets[maybe?"uncertain":"certain"].add(target);visitFile(target,testing,maybe,depth+1,ancestors);
   }
  };
  visitFile(root,testRoot,false,0,new Set());return {certain:[...targets.certain],uncertain:[...targets.uncertain]};
 };
};

const libraryTestModules=(manifest:string,doc:CargoManifest,read:(path:string)=>string|null,resolve:ReturnType<typeof cargoModuleResolver>,file?:string):CargoModulePaths=>{
 if(doc.lib?.test===false||doc.lib===undefined&&doc.package?.autolib===false)return {certain:[],uncertain:[]};
 const root=unix.normalize(unix.join(unix.dirname(manifest),typeof doc.lib?.path==="string"?doc.lib.path:"src/lib.rs"));
 const source=read(root);if(source===null)return {certain:[],uncertain:[]};
 const paths=resolve(root,false,file,source);
 return {certain:[root,...paths.certain],uncertain:paths.uncertain};
};

/** 📇️ Indexes explicit Cargo test roots and their literal test module paths. */
export function testFileCargoTargetManifestsV1(manifests:readonly string[],read:(path:string)=>string|null):TestFileCargoIndexV1{
 const index={certain:new Map<string,Set<string>>(),uncertain:new Map<string,Set<string>>()},resolve=cargoModuleResolver(read);
 const add=(kind:"certain"|"uncertain",file:string,manifest:string)=>{let owners=index[kind].get(file);if(owners===undefined){owners=new Set();index[kind].set(file,owners);}owners.add(manifest);};
 const addPaths=(paths:CargoModulePaths,manifest:string,conditional=false)=>{for(const kind of ["certain","uncertain"] as const)for(const file of paths[kind])add(conditional?"uncertain":kind,file,manifest);};
 for(const manifest of manifests){
  const text=read(manifest);if(text===null)continue;
  const doc=cargoManifest(text);if(typeof doc.package?.name!=="string")continue;
  addPaths(libraryTestModules(manifest,doc,read,resolve),manifest);
  for(const {root,conditional} of cargoTestRoots(unix.dirname(manifest),doc,read)){
   add(conditional?"uncertain":"certain",root,manifest);
   addPaths(resolve(root,true),manifest,conditional);
  }
 }
 const values=(map:Map<string,Set<string>>)=>new Map([...map].map(([file,owners])=>[file,[...owners]] as const));
 return {certain:values(index.certain),uncertain:values(index.uncertain)};
}

/** 🗺️ Maps a Rust test file to a proven Cargo test root or included test module, checking its explicit component workspace only when closer domains have no owner. */
export function testFileCargoSelectionV1(file:string,read:(path:string)=>string|null,rules:Pick<TestFilePolicyV1,"native">,siblings:(manifest:string,domain:string,file:string)=>readonly string[]=()=>[]):TestFileCargoSelectionV1{
 let nearest:string|undefined;
 const resolve=cargoModuleResolver(read),included:TestFileCargoSelectionV1[]=[],direct:TestFileCargoSelectionV1[]=[],uncertain:TestFileCargoSelectionV1[]=[],seen=new Set<string>(),domains:string[]=[];
 const inspect=(manifest:string,doc:CargoManifest,crate:string)=>{
  if(seen.has(manifest))return;
  seen.add(manifest);
  const candidate=unix.dirname(manifest);
  const library=libraryTestModules(manifest,doc,read,resolve,file),lib:TestFileCargoSelectionV1=Object.freeze({crate,kind:"lib",target:null,manifest,program:"repo",arguments:Object.freeze([...rules.native.cargo.arguments,"test","--manifest-path",manifest,"-p",crate,"--lib"])});
  if(library.certain.includes(file))included.push(lib);
  if(library.uncertain.includes(file))uncertain.push(lib);
  for(const {root,name,conditional} of cargoTestRoots(candidate,doc,read,file)){
   const selection:TestFileCargoSelectionV1=Object.freeze({crate,kind:"test",target:name,manifest,program:"repo",arguments:Object.freeze([...rules.native.cargo.arguments,"test","--manifest-path",manifest,"-p",crate,"--test",name])});
   if(root===file){(conditional?uncertain:direct).push(selection);continue;}
   const paths=resolve(root,true,file);if(paths.uncertain.includes(file)||conditional&&paths.certain.includes(file))uncertain.push(selection);else if(paths.certain.includes(file))included.push(selection);
  }
 };
 for(let directory=unix.dirname(file);;directory=unix.dirname(directory)){
  for(const candidate of rules.native.cargo.manifestLocations.map(location=>location==="."?directory:unix.join(directory,location))){
   const manifest=unix.join(candidate,rules.native.cargo.manifest),text=read(manifest);
   if(text===null)continue;
   const doc=cargoManifest(text),crate=doc.package?.name;
   if(typeof crate!=="string")continue;
   if(!domains.includes(directory))domains.push(directory);
   nearest??=manifest;
   inspect(manifest,doc,crate);
  }
  if(directory==="."||directory==="/")break;
 }
 if(nearest!==undefined){
  const inspectDomain=(domain:string)=>{for(const manifest of siblings(nearest!,domain,file)){const text=read(manifest);if(text===null)continue;const doc=cargoManifest(text),crate=doc.package?.name;if(typeof crate==="string")inspect(manifest,doc,crate);}};
  for(const domain of domains.slice(0,2))inspectDomain(domain);
  if(direct.length===0&&included.length===0&&uncertain.length===0){
   const text=read(nearest),workspace=text===null?undefined:cargoManifest(text).package?.workspace;
   if(typeof workspace==="string"&&!unix.isAbsolute(workspace)&&!workspace.includes("\\")){
    const domain=unix.normalize(unix.join(unix.dirname(nearest),workspace)),manifest=domain+"/Cargo.toml",workspaceText=read(manifest);
    if(domain!=="."&&domain!==".."&&!domain.startsWith("../")&&covers(domain,file)&&!domains.slice(0,2).includes(domain)&&workspaceText!==null&&cargoManifest(workspaceText).workspace!==undefined)inspectDomain(domain);
   }
  }
 }
 if(uncertain.length>0)throw refuseTestFileV1("invalid","runner.cargo-conditional",{file,targets:uncertain.map(row=>row.crate+":"+row.target).join(", ")});
 const matches=[...direct,...included];
 if(matches.length>1)throw refuseTestFileV1("invalid","runner.cargo-ambiguous",{file,targets:matches.map(row=>row.crate+":"+row.target).join(", ")});
 if(matches.length===1)return matches[0]!;
 if(nearest===undefined)throw refuseTestFileV1("invalid","runner.cargo-manifest",{file});
 throw refuseTestFileV1("invalid","runner.cargo-target",{file});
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

/** 📊️ Counts complete Cargo summaries as bounded diagnostic chunks arrive. */
export function createTestFileCargoCountStreamV1(){
 let pending="",discard=false,pass=0,fail=0,found=false;
 const accept=(line:string)=>{const count=testFileCargoCountsV1(line);if(count){pass+=count.pass;fail+=count.fail;found=true;}};
 return {write(text:string){for(const part of text.split(/(?<=\n)/u)){if(!discard){pending+=part;if(pending.length>4096){pending="";discard=true;}}if(part.endsWith("\n")){if(!discard)accept(pending);pending="";discard=false;}}},counts(){const last=discard?undefined:testFileCargoCountsV1(pending);return found||last?{pass:pass+(last?.pass??0),fail:fail+(last?.fail??0)}:undefined;}};
}

/** 🔢️ Adds up the counts of every `test result:` line cargo prints, one per test target. */
export function testFileCargoCountsV1(output:string):Readonly<{pass:number;fail:number}>|undefined{
 let pass=0,fail=0,found=false;
 for(const match of output.matchAll(/^test result: \w+\. (\d+) passed; (\d+) failed;/gmu)){found=true;pass+=Number(match[1]);fail+=Number(match[2]);}
 return found?Object.freeze({pass,fail}):undefined;
}
