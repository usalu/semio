import {typecheckSelectionPathsV1,typecheckSelectionV1} from "../🔏️configuration/🟦️.ts";
import {readUsedRecordV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📋️used-record/🟦️.ts";
import {beforeAll,expect,test} from "bun:test";
import observations from "../🏭️generated-inputs/📊️observations/🔣️.json" with {type:"json"};
import observationVectors from "../🏭️generated-inputs/📊️observations/🧪️tests/vectors.json" with {type:"json"};
import wasmProducers from "../🏭️generated-inputs/📊️observations/🧪️tests/wasm.json" with {type:"json"};
import Ajv from "ajv";
import ts from "typescript";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,renameSync,rmSync,unlinkSync,utimesSync,writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {listIndexedFilesV1} from "../📇️listing/🟦️.ts";
import {spawn,spawnSync} from "node:child_process";
import {tmpdir} from "node:os";
import {dirname,join,relative,resolve} from "node:path";
import {CATALOG_LANGUAGES_V1,placeholdersV1,textV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import policy from "../🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import texts from "../📖️texts/🔣️.json" with {type:"json"};
import corpus from "./🧫️fixtures/🔣️.json" with {type:"json"};
import compilerFileList from "./🧫️fixtures/compiler-file-list.json" with {type:"json"};
import nativePlan from "./🧫️fixtures/native-plan.json" with {type:"json"};
import compilerExit from "./🧫️fixtures/compiler-exit.json" with {type:"json"};
import catalogue from "../../⚙️operations/🔣️catalog.json" with {type:"json"};
import {declarationDriftV1,declarationExportsV1,declarationStubsV1,scriptExportsV1} from "../🧾️declarations/🟦️.ts";
import {typecheckCompileV1,typecheckSplitFileListV1,importKeysV1,planTypecheckV1,readTypecheckPolicyV1,renderTypecheckResultV1,resolveTypecheckPathsV1,runTypecheckV1,typecheckAllPairsV1,typecheckArgumentsV1,typecheckCacheDirectoryV1,typecheckHeapMegabytesV1,typecheckConfigurationV1,typecheckDiagnosticsV1,typecheckDriftV1,typecheckImportersV1,typecheckOptionNamesV1,typecheckProjectOfV1,validateTypecheckDocumentV1,type TypecheckCompileV1,type TypecheckPortsV1} from "../🟦️.ts";
import {TYPECHECK_TEXTS_V1,typecheckTextV1} from "../📖️texts/🟦️.ts";
import {failedProducerOwnersV1,planProducerBatchesV1,readProjectTargetsV1} from "../🏭️generated-inputs/📦️batches/🟦️.ts";
import {childRunFolderV1,firstChildFailureLineV1,produceTypecheckInputsV1,runTypecheckCliV1} from "../⌨️command/🟦️.ts";
import {cargoGeneratorSourcesV1,typecheckProgramOutputsV1,readAskedOwnersV1,typecheckPatternFilesV1,typecheckStaleTargetsV1,writeAskedOwnersV1,readGeneratorContractsV1,typecheckImportedOwnersV1,typecheckOutputStampV1,readWasmProducersV1,typecheckResolveDeclarationsV1,typecheckMissingModulesV1,typecheckPendingTargetsV1,typecheckProducersV1} from "../🏭️generated-inputs/🟦️.ts";

const root=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const ajv=new Ajv({strict:false,allowUnionTypes:true}),validator=(name:string)=>ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:`#/definitions/${name}`});
const refusal=(run:()=>unknown):string|undefined=>{try{run();return undefined;}catch(error){return String((error as {key?:string}).key).replace(/^typecheck\./u,"");}};
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=realpathSync(mkdtempSync(join(tmpdir(),"semio-tc-")));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
/** 🧪️ A scratch directory run without the declared machine state, so the managed products of the directory lie below it as they do on a machine that declares none. */
const isolated=(run:(directory:string)=>void|Promise<void>)=>scratch(async directory=>{const saved=process.env.SEMIO_MACHINE_STATE_DIRECTORY;delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;try{await run(directory);}finally{if(saved!==undefined)process.env.SEMIO_MACHINE_STATE_DIRECTORY=saved;}});
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const miniPolicy=(overrides:Record<string,unknown>={})=>({...policy,projects:[{id:"mini",roots:["lib"],tsconfig:"tsconfig.json"}],scanRoots:["lib"],...overrides}) as typeof policy;

test("generated owner verifier admits only stable matching source and actual outputs",scratch(async directory=>{
 const {TYPECHECK_OWNER_VERIFIER_V1,verifyTypecheckOwnerV1,checkTypecheckOwnerV1}=await import("../🏭️generated-inputs/✅️owner-verifier/🟦️.ts"),here=join(import.meta.dir,"../🏭️generated-inputs/✅️owner-verifier"),cases=JSON.parse(readFileSync(join(here,"🧫️cases.json"),"utf8"));
 expect(new Ajv({strict:true}).validate(JSON.parse(readFileSync(join(here,"🧬️schema.json"),"utf8")),TYPECHECK_OWNER_VERIFIER_V1)).toBe(true);
 expect(new Ajv({strict:true}).validate(JSON.parse(readFileSync(join(here,"🧫️schema.json"),"utf8")),cases)).toBe(true);
 const actualContract=readGeneratorContractsV1().find(item=>item.target===TYPECHECK_OWNER_VERIFIER_V1.target)!;
 expect(await checkTypecheckOwnerV1({...actualContract,inputs:[]},directory,directory,process.env)).toBe(false);
 expect(await checkTypecheckOwnerV1({...actualContract,roots:[]},directory,directory,process.env)).toBe(false);
 const live=join(directory,"live"),snapshot=join(directory,"snapshot"),row={target:TYPECHECK_OWNER_VERIFIER_V1.target,inputs:["input.txt"],roots:["output.txt"]};
 for(const c of cases.cases){
  write(live,"input.txt",c.liveInput);write(snapshot,"input.txt",c.snapshotInput);write(live,"output.txt",c.output);write(snapshot,"output.txt",c.output);
  const actual=await verifyTypecheckOwnerV1(row,live,snapshot,async()=>{
   const same=readFileSync(join(live,"input.txt"),"utf8")===readFileSync(join(live,"output.txt"),"utf8");
   if(c.change!=="none")write(live,c.change==="input"?"input.txt":"output.txt","changed");
   return same;
  });
  expect(actual,c.name).toBe(c.expected);
 }
 write(live,"input.txt","same");write(snapshot,"input.txt","same");write(live,"output.txt","same");write(snapshot,"output.txt","same");
 const controller=new AbortController();await expect(verifyTypecheckOwnerV1(row,live,snapshot,async()=>{controller.abort();return true;},controller.signal)).rejects.toBeDefined();
}));

test("the policy satisfies its closed schema under the in-repo validator and under Ajv, and both reject the same mutations",()=>{
 const check=validator("Policy");
 expect(check(policy),JSON.stringify(check.errors?.[0])).toBe(true);
 expect(validateTypecheckDocumentV1("Policy",policy)).toEqual([]);
 expect(readTypecheckPolicyV1()).toBe(policy as never);
 const mutations:Record<string,(value:any)=>void>={extra:value=>{value.extra=1;},noProjects:value=>{delete value.projects;},badProject:value=>{value.projects[0].id="Nope";},noRoots:value=>{value.projects[0].roots=[];},badLimit:value=>{value.limits.maximumFiles=0;},badBudget:value=>{value.budgetMs=5;},missingWorkflowBudget:value=>{delete value.workflowBudgetMs;},badWorkflowBudget:value=>{value.workflowBudgetMs=5;},missingStaleRefresh:value=>{delete value.staleRefreshMs;},badStaleRefresh:value=>{value.staleRefreshMs=5;},badVariable:value=>{value.cache.variable="lower";},badExtension:value=>{value.checkExtensions=["ts"];}};
 for(const [name,mutate] of Object.entries(mutations)){
  const copy=JSON.parse(JSON.stringify(policy));
  mutate(copy);
  expect(check(copy),name).toBe(false);
  expect(validateTypecheckDocumentV1("Policy",copy).length,name).toBeGreaterThan(0);
 }
});

test("every declared root, project configuration, scan root and the compiler script exist in the checkout",()=>{
 for(const project of policy.projects){expect(existsSync(join(root,project.tsconfig)),project.tsconfig).toBe(true);for(const projectRoot of project.roots)expect(existsSync(join(root,projectRoot)),projectRoot).toBe(true);}
 expect(existsSync(join(root,policy.fallback.tsconfig))).toBe(true);
 for(const scan of policy.scanRoots)expect(existsSync(join(root,scan)),scan).toBe(true);
 expect(existsSync(join(root,policy.compiler.script))).toBe(true);
 expect(typecheckProjectOfV1(policy.projects[0]!.roots[0]+"/x/🟦️.ts").id).toBe("library");
 expect(typecheckProjectOfV1("🧰️framework/📦️packages/🟦️typescript/🟦️.ts").id).toBe(policy.fallback.id);
});

test("the texts exist in English and German with the same placeholders, and the catalogue states the operation, its flags and its examples in both languages",()=>{
 for(const [key,message] of Object.entries(texts.messages)){
  expect(CATALOG_LANGUAGES_V1.map(language=>[...placeholdersV1((message as Record<string,string>)[language]!)].sort().join(",")).filter((value,index,all)=>value!==all[0]),key).toEqual([]);
  for(const language of CATALOG_LANGUAGES_V1)expect(textV1(TYPECHECK_TEXTS_V1.catalog,key as never,language,Object.fromEntries(placeholdersV1((message as Record<string,string>)[language]!).map(name=>[name,"x"])))).toBeTypeOf("string");
 }
 const operation=catalogue.operations.find(row=>row.name==="typecheck")!;
 expect(operation.requires).toBe("none");
 expect(operation.summary.en&&operation.summary.de).toBeTruthy();
 expect(operation.examples.length).toBeGreaterThan(1);
 for(const example of operation.examples)expect(example.description.en&&example.description.de).toBeTruthy();
 for(const note of operation.notes??[])expect(note.en&&note.de).toBeTruthy();
 const names=typecheckOptionNamesV1();
 expect([...operation.flags].sort()).toEqual([...names.plain].sort());
 for(const flag of operation.flags){const row=catalogue.flags.find(candidate=>candidate.name===flag&&(candidate.operations as readonly string[]).includes("typecheck"));expect(row,flag).toBeDefined();expect(row!.description.en&&row!.description.de).toBeTruthy();}
 expect(operation.synopsis).toContain("<path>");
});

test("arguments: flags, paths after --, language, and every refusal is data in both languages",()=>{
 const parsed=typecheckArgumentsV1(["--json","--no-importers","--language=de","a.ts","--","--odd.ts","a.ts"]);
 expect(parsed).toEqual({paths:["a.ts","--odd.ts"],json:true,dryRun:false,noImporters:true,allErrors:false,declarations:false,local:false,language:"de"});
 expect(typecheckArgumentsV1(["--declarations"]).paths).toEqual([]);
 expect(refusal(()=>typecheckArgumentsV1([]))).toBe("usage");
 expect(refusal(()=>typecheckArgumentsV1(["--nope","a.ts"]))).toBe("option.unknown");
 expect(refusal(()=>typecheckArgumentsV1(["--json=1","a.ts"]))).toBe("option.unknown");
 expect(refusal(()=>typecheckArgumentsV1(["--language"]))).toBe("option.value");
 expect(refusal(()=>typecheckArgumentsV1(["--language=fr","a.ts"]))).toBe("language.unknown");
 expect(refusal(()=>typecheckArgumentsV1(Array.from({length:policy.limits.maximumFiles+1},(_,index)=>"f"+index+".ts")))).toBe("files.too-many");
});

test("path resolution: a file, a folder, a script standing for its declaration, and refusals",scratch(directory=>{
 write(directory,"MODULE.bazel","");
 write(directory,"lib/a/🟦️.ts","export const a=1;");
 write(directory,"lib/a/🟨️.mjs","export const b=1;");
 write(directory,"lib/a/🟨️.d.mts","export const b:1;");
 write(directory,"lib/c/🟨️.mjs","export const c=1;");
 write(directory,"lib/node_modules/x/🟦️.ts","");
 write(directory,"notes.md","");
 const limits=miniPolicy(),resolved=resolveTypecheckPathsV1(directory,directory,["lib/a"],limits);
 expect(resolved.check).toEqual(["lib/a/🟦️.ts","lib/a/🟨️.d.mts"]);
 expect(resolved.pairs).toEqual([{script:"lib/a/🟨️.mjs",declaration:"lib/a/🟨️.d.mts"}]);
 expect(resolveTypecheckPathsV1(directory,join(directory,"lib"),["a/🟨️.mjs"],limits).check).toEqual(["lib/a/🟨️.d.mts"]);
 expect(resolveTypecheckPathsV1(directory,directory,["lib/c/🟨️.mjs"],limits)).toEqual({check:[],pairs:[]});
 expect(refusal(()=>resolveTypecheckPathsV1(directory,directory,["nope.ts"],limits))).toBe("path.missing");
 expect(refusal(()=>resolveTypecheckPathsV1(directory,directory,["notes.md"],limits))).toBe("path.nothing");
 expect(refusal(()=>resolveTypecheckPathsV1(directory,directory,[tmpdir()],limits))).toBe("path.outside");
 const live=mkdtempSync(join(tmpdir(),"live-"));try{write(live,"lib/a/🟦️.ts","");
 expect(resolveTypecheckPathsV1(directory,directory,[join(live,"lib/a")],limits,live).check).toEqual(["lib/a/🟦️.ts","lib/a/🟨️.d.mts"]);
 expect(resolveTypecheckPathsV1(directory,directory,[join(live,"lib/a/🟦️.ts")],limits,live).check).toEqual(["lib/a/🟦️.ts"]);
 expect(refusal(()=>resolveTypecheckPathsV1(directory,directory,[join(live,"lib/a")],limits))).toBe("path.outside");
 expect(refusal(()=>resolveTypecheckPathsV1(directory,directory,[tmpdir()],limits,live))).toBe("path.outside");
 }finally{rmSync(live,{recursive:true,force:true});}
}));

test("import keys: relative specifiers of every import form resolve to extensionless keys where .mjs, .d.mts and .ts meet; bare packages are ignored",()=>{
 for(const row of corpus.imports)expect([...importKeysV1(row.file,row.text)].sort()).toEqual([...row.keys].sort());
});

test("importers are found, indexed in the cache and re-read only when a file changed",scratch(directory=>{
 write(directory,"lib/leaf/🟦️.ts","export const leaf=1;");
 write(directory,"lib/user/🟦️.ts","import {leaf} from \"../leaf/🟦️.ts\";export const user=leaf;");
 write(directory,"lib/script/🟨️.d.mts","export const s:number;");
 write(directory,"lib/via/🟦️.ts","import {s} from \"../script/🟨️.mjs\";export const v=s;");
 write(directory,"lib/other/🟦️.ts","export const o=1;");
 const limits=miniPolicy(),cache=join(directory,"cache");
 expect(typecheckImportersV1(directory,["lib/leaf/🟦️.ts"],cache,limits)).toEqual(["lib/user/🟦️.ts"]);
 expect(typecheckImportersV1(directory,["lib/script/🟨️.d.mts"],cache,limits)).toEqual(["lib/via/🟦️.ts"]);
 const index=JSON.parse(readFileSync(join(cache,"imports.json"),"utf8"));
 expect(Object.keys(index).length).toBe(5);
 write(directory,"lib/other/🟦️.ts","import {leaf} from \"../leaf/🟦️.ts\";export const o=leaf;");
 expect(typecheckImportersV1(directory,["lib/leaf/🟦️.ts"],cache,limits)).toEqual(["lib/other/🟦️.ts","lib/user/🟦️.ts"]);
}));

test("the plan groups files by project, checks every direct importer, fills up to the limit with further ones and names the rest, and honours --no-importers",scratch(directory=>{
 write(directory,"lib/leaf/🟦️.ts","export const leaf=1;");
 for(let index=0;index<3;index++)write(directory,`lib/u${index}/🟦️.ts`,"import {leaf} from \"../leaf/🟦️.ts\";\nexport const u=leaf;");
 for(let index=0;index<2;index++)write(directory,`lib/far${index}/🟦️.ts`,"import {u} from \"../u0/🟦️.ts\";");
 const touched={check:["lib/leaf/🟦️.ts"],pairs:[]},cache=join(directory,"cache"),within=(maximumImporters:number)=>planTypecheckV1(directory,touched,{noImporters:false},cache,miniPolicy({limits:{...policy.limits,maximumImporters}}));
 expect([within(2).importers,within(2).unjudged,within(2).truncated]).toEqual([["lib/u0/🟦️.ts","lib/u1/🟦️.ts","lib/u2/🟦️.ts"],["lib/far0/🟦️.ts","lib/far1/🟦️.ts"],true]);
 expect([within(4).importers.length,within(4).unjudged]).toEqual([4,["lib/far1/🟦️.ts"]]);
 const roomy=planTypecheckV1(directory,touched,{noImporters:false},cache,miniPolicy());
 expect([roomy.files.length,roomy.truncated,roomy.groups.get("mini")!.files.length]).toEqual([6,false,6]);
 expect(planTypecheckV1(directory,touched,{noImporters:true},cache,miniPolicy()).files).toEqual(["lib/leaf/🟦️.ts"]);
 expect(validateTypecheckDocumentV1("Plan",{version:1,touched:roomy.touched,importers:roomy.importers,truncated:roomy.truncated,unjudged:roomy.unjudged,project:roomy.project,files:roomy.files})).toEqual([]);
}));

for(const direct of [400,401])test(`with ${direct} direct importers at the declared limit of 400 every one is checked and the further one is named, never dropped`,scratch(directory=>{
 write(directory,"lib/leaf/🟦️.ts","export const leaf=1;");
 for(let index=0;index<direct;index++)write(directory,`lib/u${String(index).padStart(3,"0")}/🟦️.ts`,"import {leaf} from \"../leaf/🟦️.ts\";\nexport const u=leaf;");
 write(directory,"lib/far/🟦️.ts","import {u} from \"../u000/🟦️.ts\";");
 const plan=planTypecheckV1(directory,{check:["lib/leaf/🟦️.ts"],pairs:[]},{noImporters:false},join(directory,"cache"),miniPolicy());
 expect(policy.limits.maximumImporters).toBe(400);
 expect([plan.direct,plan.importers.length,plan.unjudged]).toEqual([direct,direct,["lib/far/🟦️.ts"]]);
}),60000);

test("the configuration extends the project, writes its build state into the machine cache and names exactly the files",()=>{
 const project={id:"library",tsconfig:"a/tsconfig.json"},files=["x/🟦️.ts","y/🟦️.ts"];
 const configuration=JSON.parse(typecheckConfigurationV1("/checkout",project,files,"/cache/dir",policy));
 const selection=typecheckSelectionV1(project,files,policy.compiler.typeRoots);
 expect(configuration).toEqual({extends:"/checkout/a/tsconfig.json",compilerOptions:{noEmit:true,incremental:true,tsBuildInfoFile:typecheckSelectionPathsV1("/cache/dir",project.id,selection).incremental,typeRoots:["/checkout/node_modules/@types"],pretty:false},include:[],files:["/checkout/x/🟦️.ts","/checkout/y/🟦️.ts"]});
});

test("the machine cache directory follows the variable first, then the platform's user cache, one folder per checkout",()=>{
 expect(typecheckCacheDirectoryV1("/a",{SEMIO_TYPECHECK_CACHE:"/c"},policy,"linux","/h")).toBe(typecheckCacheDirectoryV1("/a",{SEMIO_TYPECHECK_CACHE:"/c"},policy,"darwin","/h"));
 expect(typecheckCacheDirectoryV1("/a",{},policy,"darwin","/h")).toMatch(/^\/h\/Library\/Caches\/semio\/typecheck\/[0-9a-f]{12}$/u);
 expect(typecheckCacheDirectoryV1("/a",{XDG_CACHE_HOME:"/x"},policy,"linux","/h")).toMatch(/^\/x\/semio\/typecheck\/[0-9a-f]{12}$/u);
 expect(typecheckCacheDirectoryV1("/a",{LOCALAPPDATA:"C:/L"},policy,"win32","/h").replaceAll("\\","/")).toMatch(/^C:\/L\/semio\/typecheck\/[0-9a-f]{12}$/u);
 expect(typecheckCacheDirectoryV1("/a",{},policy,"linux","/h")).not.toBe(typecheckCacheDirectoryV1("/b",{},policy,"linux","/h"));
});

test("compiler output becomes diagnostics: continuation lines join, files outside the named set are flagged, file-less errors are kept",()=>{
 const rows=typecheckDiagnosticsV1(corpus.diagnostics.output,"/root",new Set(corpus.diagnostics.checked),policy);
 expect(rows).toEqual(corpus.diagnostics.rows as never);
 expect(typecheckDiagnosticsV1("/root/a/b.ts(1,2): error TS1: m\n","/root",new Set(["a/b.ts"]),policy)[0]!.file).toBe("a/b.ts");
});

test("declaration drift: every script export is declared, no phantom function, constant or class, equal parameter counts, comments and strings ignored",()=>{
 for(const row of corpus.pairs){
  const found=declarationDriftV1(row.script,row.declaration).map(item=>item.kind==="arity"?[item.name,item.kind,item.expected,item.found]:[item.name,item.kind]);
  expect(found,row.id).toEqual(row.drift as never);
 }
});

test("generated stubs close the drift they are made for and keep the arity of the script",()=>{
 const script="export function alpha(a,b=1,{c},...rest){}\nexport const beta=(x,y)=>x;\nexport const gamma=3;\nexport class Delta{}\nexport default function(a){}\n",declaration="export const unrelated:1;\n";
 const names=declarationDriftV1(script,declaration).filter(row=>row.kind==="undeclared").map(row=>row.name),stubs=declarationStubsV1(script,names);
 expect(stubs).toContain("export function alpha(a: any, b: any, argument3: any, ...rest: any[]): any;");
 expect(declarationDriftV1(script,declaration+stubs).filter(row=>row.kind!=="phantom")).toEqual([]);
 expect(declarationStubsV1(script,[])).toBe("");
 const barrel="export{x as y,z}from\"./m.mjs\";\nexport{w}from'./n.mjs';\n",rows=declarationDriftV1(barrel,"").map(row=>row.name),barrelStubs=declarationStubsV1(barrel,rows);
 expect(barrelStubs).toBe("export {w} from \"./n.mjs\";\nexport {x as y, z} from \"./m.mjs\";\n");
 expect(declarationDriftV1(barrel,barrelStubs)).toEqual([]);
});

const typeScriptExports=(text:string,file:string):Map<string,string>=>{
 const sourceFile=ts.createSourceFile(file,text,ts.ScriptTarget.ESNext,true),table=new Map<string,Set<string>>(),add=(name:string,value:string)=>{(table.get(name)??table.set(name,new Set()).get(name)!).add(value);};
 const modifiers=(node:ts.Node)=>ts.canHaveModifiers(node)?ts.getModifiers(node)??[]:[],exported=(node:ts.Node)=>modifiers(node).some(item=>item.kind===ts.SyntaxKind.ExportKeyword),defaulted=(node:ts.Node)=>modifiers(node).some(item=>item.kind===ts.SyntaxKind.DefaultKeyword);
 const arity=(parameters:readonly ts.ParameterDeclaration[])=>{const own=parameters.filter(item=>!(ts.isIdentifier(item.name)&&item.name.text==="this"));return own.filter(item=>!item.dotDotDotToken).length+(own.some(item=>item.dotDotDotToken)?"+":"");};
 for(const statement of sourceFile.statements){
  if(ts.isFunctionDeclaration(statement)&&exported(statement))add(defaulted(statement)?"default":statement.name?.text??"?","fn:"+arity(statement.parameters));
  else if(ts.isClassDeclaration(statement)&&exported(statement))add(defaulted(statement)?"default":statement.name!.text,"class");
  else if(ts.isVariableStatement(statement)&&exported(statement)){
   for(const declaration of statement.declarationList.declarations){
    if(!ts.isIdentifier(declaration.name))continue;
    const initializer=declaration.initializer;
    if(initializer&&(ts.isArrowFunction(initializer)||ts.isFunctionExpression(initializer)))add(declaration.name.text,"fn:"+arity(initializer.parameters));
    else if(declaration.type&&ts.isFunctionTypeNode(declaration.type))add(declaration.name.text,"fn:"+arity(declaration.type.parameters));
    else add(declaration.name.text,"value");
   }
  }else if(ts.isExportDeclaration(statement)){
   if(statement.exportClause&&ts.isNamedExports(statement.exportClause))for(const item of statement.exportClause.elements)add(item.name.text,statement.isTypeOnly||item.isTypeOnly?"type":"reexport");
   else if(statement.exportClause&&ts.isNamespaceExport(statement.exportClause))add(statement.exportClause.name.text,"reexport");
   else add("*","star");
  }else if(ts.isExportAssignment(statement))add("default","value");
  else if((ts.isInterfaceDeclaration(statement)||ts.isTypeAliasDeclaration(statement)||ts.isEnumDeclaration(statement)||ts.isModuleDeclaration(statement))&&exported(statement))add((statement as any).name.text,"type");
 }
 return new Map([...table].map(([name,values])=>[name,[...new Set([...values].map(value=>value.startsWith("fn:")?"fn":value))].sort().join(",")+"/"+[...new Set([...values].filter(value=>value.startsWith("fn:")).flatMap(value=>value.slice(3).split("|")))].sort().join("|")]));
};
const listingDirectory=join(tmpdir(),"semio-typecheck-listing-v1");
const scanned:{pairs:ReturnType<typeof typecheckAllPairsV1>;sources:string[]}={pairs:[],sources:[]};
/** 🧪️ The one walk of the library, shared by the declaration tests and the product: built in the setup (cancellable by its signal, progress on stderr), so the timed tests only read the stored listing. */
beforeAll(()=>{
 const signal=AbortSignal.timeout(600000);let last=0;
 const progress=(directories:number)=>{if(directories-last>=4000){last=directories;process.stderr.write(`[typecheck-listing] ${directories} directories listed\n`);}};
 scanned.pairs=typecheckAllPairsV1(root,policy,listingDirectory,{signal,progress});
 scanned.sources=listIndexedFilesV1(policy.scanRoots.map(scan=>join(root,scan)),{skipDirectories:policy.skipDirectories,accepts:path=>path.endsWith(".mjs")||path.endsWith(".d.mts")},join(listingDirectory,"sources.json"),{},{signal,progress}).map(path=>relative(root,path));
},600000);
const sources=(directory:string):string[]=>scanned.sources.filter(file=>file.startsWith(directory+"/")||file.startsWith(directory+"\\"));
const ours=(table:ReturnType<typeof scriptExportsV1>):Map<string,string>=>{
 const rows=new Map<string,string>();
 for(const [name,row] of table.names)rows.set(name,[...new Set(row.kinds.map(kind=>kind==="function"?"fn":kind))].sort().join(",")+"/"+[...new Set(row.arities.map(arity=>arity.count+(arity.rest?"+":"")))].sort().join("|"));
 if(table.star)rows.set("*","star/");
 return rows;
};

const indexFile=join(tmpdir(),"semio-typecheck-declaration-index-v1.json");
const digestOf=(...parts:readonly string[]):string=>createHash("sha256").update(parts.join("\u0000")).digest("hex");
const indexVersion=digestOf(typeScriptExports.toString(),ours.toString(),readFileSync(new URL("../🧾️declarations/🟦️.ts",import.meta.url),"utf8"));
const indexed=(table:Record<string,unknown>,key:string,compute:()=>unknown):unknown=>{const full=indexVersion+key;return full in table?table[full]:(table[full]=compute());};
const openIndex=():Record<string,unknown>=>{try{return JSON.parse(readFileSync(indexFile,"utf8")) as Record<string,unknown>;}catch{return{};}};
const saveIndex=(table:Record<string,unknown>)=>{const keep=Object.fromEntries(Object.entries(table).filter(([key])=>key.startsWith(indexVersion)));writeFileSync(indexFile+"."+process.pid,JSON.stringify(keep));renameSync(indexFile+"."+process.pid,indexFile);};

/** 🧪️ The scanner is compared with the TypeScript parser once per file content: the verdict of a file is stored under the digest of its text and of both scanners, so an unchanged file is never parsed again (a changed file or a changed scanner is). */
test("the declaration scanner reads every script and declaration of the build library and the process module exactly as the TypeScript parser does (names, kinds, parameter counts)",()=>{
 const table=openIndex();let files=0;
 const failures:string[]=[];
 for(const scan of policy.scanRoots)for(const file of sources(scan)){
  const text=readFileSync(join(root,file),"utf8"),declaration=file.endsWith(".d.mts");
  files++;
  failures.push(...indexed(table,digestOf("scan",file,text),()=>{
   const rows:string[]=[],expected=typeScriptExports(text,file),found=ours(declaration?declarationExportsV1(text):scriptExportsV1(text));
   for(const name of new Set([...expected.keys(),...found.keys()])){
    const left=expected.get(name),right=found.get(name);
    if(left===undefined&&right==="type/"||left==="type/"&&right===undefined)continue;
    if(left!==right)rows.push(`${file}: ${name}: ${left} != ${right}`);
   }
   return rows;
  }) as string[]);
 }
 saveIndex(table);
 expect(failures).toEqual([]);
 expect(files).toBeGreaterThan(200);
});

/** 🧪️ Every pair is judged once per content of its script and its declaration, by the product function itself. */
test("DECLARATION DRIFT LAW: every hand-written .d.mts of the library declares every export of its .mjs, no function, constant or class the script lacks, with the same parameter count",()=>{
 const pairs=scanned.pairs,table=openIndex();
 expect(pairs.length).toBeGreaterThan(200);
 const rows=pairs.flatMap(pair=>indexed(table,digestOf("drift",pair.script,readFileSync(resolve(root,pair.script),"utf8"),readFileSync(resolve(root,pair.declaration),"utf8")),()=>typecheckDriftV1(root,[pair]).map(row=>`${row.declaration}: ${row.kind} ${row.name}${row.expected===undefined?"":" "+row.found+"!="+row.expected}`)) as string[]);
 saveIndex(table);
 expect(rows).toEqual([]);
});

const compileWith=(output:string,status=1):TypecheckCompileV1=>async()=>({status,output});

test("the compiler file list binds imports whose physical paths contain spaces",scratch(directory=>{
 const [entry,model]=compilerFileList.files as [string,string];
 write(directory,entry,'import "./'+model.slice(0,-3)+'";');write(directory,model,"export const value=1;");
 write(directory,"tsconfig.json",JSON.stringify({compilerOptions:{noLib:true,types:[]},files:[entry]}));
 const compiled=spawnSync(process.execPath,[join(root,policy.compiler.script),"-p",join(directory,"tsconfig.json"),"--listFilesOnly"],{encoding:"utf8"});
 expect(compiled.status,compiled.stderr).toBe(0);
 const record=join(directory,"used.json");
 expect(typecheckSplitFileListV1(compiled.stdout+compilerFileList.diagnostic,directory,{SEMIO_SOURCE_SNAPSHOT_USED:record})).toBe(compilerFileList.diagnostic);
 expect(readUsedRecordV1(record)).toEqual(compilerFileList.files);
}));

test("an externally interrupted compiler keeps its diagnostics and reports a failure",scratch(async directory=>{
 expect(validator("CompilerExitFixture")(compilerExit)).toBe(true);
 const script="compiler.js",source=`console.error(${JSON.stringify(compilerExit.diagnostic)});process.kill(process.pid,${JSON.stringify(compilerExit.signal)});`;
 write(directory,script,source);
 write(directory,"lib/a/a.ts","export const a=1;");
 write(directory,"tsconfig.json","{}");
 const independent=spawnSync(process.execPath,[join(directory,script)],{encoding:"utf8",timeout:3000});
 expect(independent.signal??independent.status).not.toBe(0);
 expect(independent.stderr).toContain(compilerExit.diagnostic);
 const limits=miniPolicy({compiler:{...policy.compiler,script}}),touched={check:["lib/a/a.ts"],pairs:[]};
 const compile:TypecheckCompileV1=request=>typecheckCompileV1({...request,environment:{...process.env,SEMIO_HOST_CAPACITY:"off"}});
 const reported=await runTypecheckV1(directory,touched,typecheckArgumentsV1(touched.check,limits),"en",{cacheDirectory:join(directory,"cache"),notice:()=>{},compile},limits).catch(error=>error);
 expect(reported.key).toBe(compilerExit.expectedKey);
 expect(reported.values?.reason).toContain(compilerExit.diagnostic);
 if(independent.signal!==null)expect(reported.values?.reason).toContain(independent.signal);
}));

test("a run fails on an error in a named file or importer, not on an error elsewhere, unless every error counts; drift fails it too",scratch(async directory=>{
 write(directory,"lib/a/🟦️.ts","export const a=1;");
 write(directory,"lib/b/🟦️.ts","import {a} from \"../a/🟦️.ts\";export const b=a;");
 write(directory,"node_modules/typescript/lib/tsc.js","");
 write(directory,"tsconfig.json","{}");
 const limits=miniPolicy({compiler:{...policy.compiler,script:"node_modules/typescript/lib/tsc.js",typeRoots:"node_modules/@types"}}),touched={check:["lib/a/🟦️.ts"],pairs:[]},options=typecheckArgumentsV1(["lib/a/🟦️.ts"],limits),cache=join(directory,"cache"),lines:string[]=[];
 const run=(output:string,more:Partial<typeof options>={},status=1)=>runTypecheckV1(directory,touched,{...options,...more},"en",{cacheDirectory:cache,compile:compileWith(output,status),notice:line=>lines.push(line)},limits);
 const clean=await run("",{},0);
 expect(clean.status).toBe("passed");
 expect([clean.files,clean.importers]).toEqual([2,1]);
 expect(validateTypecheckDocumentV1("Result",clean)).toEqual([]);
 const bad=await run("lib/b/🟦️.ts(1,1): error TS2305: nope\n");
 expect([bad.status,bad.errors,bad.elsewhere]).toEqual(["failed",1,0]);
 expect(renderTypecheckResultV1(bad,"de")).toContain("Fehler TS2305");
 expect(renderTypecheckResultV1(bad,"en")).toContain("FAILED");
 const elsewhere=await run("zzz/other.ts(1,1): error TS2305: nope\n");
 expect([elsewhere.status,elsewhere.errors,elsewhere.elsewhere]).toEqual(["passed",0,1]);
 const strict=await run("zzz/other.ts(1,1): error TS2305: nope\n",{allErrors:true});
 expect([strict.status,strict.errors]).toEqual(["failed",1]);
 write(directory,"lib/a/🟨️.mjs","export function f(a){}\n");
 write(directory,"lib/a/🟨️.d.mts","export function f():void;\n");
 const drift=await runTypecheckV1(directory,{check:["lib/a/🟨️.d.mts"],pairs:[{script:"lib/a/🟨️.mjs",declaration:"lib/a/🟨️.d.mts"}]},options,"en",{cacheDirectory:cache,compile:compileWith("",0),notice:()=>{}},limits);
 expect([drift.status,drift.drift.map(row=>row.kind)]).toEqual(["failed",["arity"]]);
 expect(renderTypecheckResultV1(drift,"en")).toContain("takes 0 parameters there but 1");
 expect(lines.some(line=>line.includes("checking 2 files"))).toBe(true);
 const project=limits.projects[0]!,selection=typecheckSelectionV1(project,["lib/a/🟨️.d.mts"],limits.compiler.typeRoots);
 expect(JSON.parse(readFileSync(typecheckSelectionPathsV1(cache,project.id,selection).configuration,"utf8")).compilerOptions.incremental).toBe(true);
 const refused=await runTypecheckV1(directory,touched,options,"en",{cacheDirectory:cache,compile:async()=>({status:null,output:""}),notice:()=>{}},limits).catch(error=>error);
 expect(refused.key).toBe("typecheck.compiler.timeout");
 const crashed=await runTypecheckV1(directory,touched,options,"en",{cacheDirectory:cache,compile:async()=>({status:2,output:"boom"}),notice:()=>{}},limits).catch(error=>error);
 expect(crashed.key).toBe("typecheck.compiler.failed");
 const controller=new AbortController();controller.abort();
 const cancelled=await runTypecheckV1(directory,touched,options,"en",{cacheDirectory:cache,compile:compileWith(""),signal:controller.signal,notice:()=>{}},limits).catch(error=>error);
 expect(cancelled.key).toBe("typecheck.cancelled");
}));

test("the command: dry run prints the plan, a missing compiler is refused with exit 2 in both languages, unknown paths exit 2",scratch(async directory=>{
 write(directory,"MODULE.bazel","");
 write(directory,"lib/a/🟦️.ts","export const a=1;");
 const out:string[]=[],notes:string[]=[],cache=join(directory,"cache");
 const run=async(args:string[],language="en")=>{out.length=0;notes.length=0;return runTypecheckCliV1(directory,args,{SEMIO_LANGUAGE:language,SEMIO_TYPECHECK_CACHE:cache},line=>out.push(line),{directory,notice:line=>notes.push(line),run:{ensureCompiler:undefined}});};
 expect(await run(["--dry-run","--json","lib/a/🟦️.ts"])).toBe(0);
 expect(JSON.parse(out.join("\n"))).toMatchObject({version:1,touched:["lib/a/🟦️.ts"],truncated:false});
 expect(await run(["--dry-run","lib/a/🟦️.ts"])).toBe(0);
 expect(out.join("\n")).toBe("touched  lib/a/🟦️.ts");
 expect(await run(["lib/a/🟦️.ts"])).toBe(2);
 expect(notes.join("\n")).toMatch(/TypeScript compiler is not installed/u);
 expect(await run(["lib/a/🟦️.ts"],"de")).toBe(2);
 expect(notes.join("\n")).toMatch(/TypeScript-Compiler fehlt/u);
 expect(await run(["nope.ts"])).toBe(2);
 expect(await run([])).toBe(2);
}));

test("one real run without the machine queue: the compiler checks a file with a type error and a clean file in the machine cache, the second call reuses the build state, and nothing in the checkout is written",scratch(async directory=>{
 const gated:TypecheckCompileV1=async request=>{const r=await typecheckCompileV1({...request,capacity:(async(_options:unknown,body:(handle:{environment:Record<string,string>;preempted:undefined})=>Promise<unknown>)=>body({environment:{},preempted:undefined})) as never});return r;};
 write(directory,"MODULE.bazel","");
 write(directory,"tsconfig.json",JSON.stringify({compilerOptions:{strict:true,noEmit:true,target:"ESNext",module:"ESNext",moduleResolution:"bundler",allowImportingTsExtensions:true,types:[]}}));
 write(directory,"lib/ok/🟦️.ts","export const ok:number=1;");
 write(directory,"lib/bad/🟦️.ts","import {ok} from \"../ok/🟦️.ts\";export const bad:string=ok;");
 const compiler=join(root,policy.compiler.script),limits=miniPolicy({compiler:{...policy.compiler,script:relative(directory,compiler),typeRoots:"types"}}),cache=join(directory,"cache"),options=typecheckArgumentsV1(["lib/ok/🟦️.ts"],limits);
 const first=await runTypecheckV1(directory,{check:["lib/ok/🟦️.ts"],pairs:[]},options,"en",{cacheDirectory:cache,compile:gated},limits);
 expect(first.status).toBe("failed");
 expect(first.diagnostics.map(row=>[row.file,row.code])).toEqual([["lib/bad/🟦️.ts","TS2322"]]);
 const project=limits.projects[0]!,selection=typecheckSelectionV1(project,["lib/bad/🟦️.ts","lib/ok/🟦️.ts"],limits.compiler.typeRoots);
 expect(existsSync(typecheckSelectionPathsV1(cache,project.id,selection).incremental)).toBe(true);
 const second=await runTypecheckV1(directory,{check:["lib/ok/🟦️.ts"],pairs:[]},{...options,noImporters:true},"en",{cacheDirectory:cache,compile:gated},limits);
 expect(second.status).toBe("passed");
 expect(existsSync(resolve(directory,"lib","ok","🟦️.js"))).toBe(false);
 expect(readFileSync(join(directory,"lib/ok/🟦️.ts"),"utf8")).toBe("export const ok:number=1;");
}),60000);
test("SMOKE with the real machine queue: one small real check passes within the measured bound of the declared check budget",scratch(async directory=>{
 const began=Date.now();
 write(directory,"MODULE.bazel","");
 write(directory,"tsconfig.json",JSON.stringify({compilerOptions:{strict:true,noEmit:true,target:"ESNext",module:"ESNext",moduleResolution:"bundler",allowImportingTsExtensions:true,types:[]}}));
 write(directory,"lib/ok/🟦️.ts","export const ok:number=1;");
 write(directory,"lib/bad/🟦️.ts","import {ok} from \"../ok/🟦️.ts\";export const bad:string=ok;");
 const compiler=join(root,policy.compiler.script),limits=miniPolicy({compiler:{...policy.compiler,script:relative(directory,compiler),typeRoots:"types"}}),cache=join(directory,"cache"),options=typecheckArgumentsV1(["lib/ok/🟦️.ts"],limits);
 const first=await runTypecheckV1(directory,{check:["lib/ok/🟦️.ts"],pairs:[]},options,"en",{cacheDirectory:cache},limits);
 expect(first.status).toBe("failed");
 expect(first.diagnostics.map(row=>[row.file,row.code])).toEqual([["lib/bad/🟦️.ts","TS2322"]]);
 const project=limits.projects[0]!,selection=typecheckSelectionV1(project,["lib/bad/🟦️.ts","lib/ok/🟦️.ts"],limits.compiler.typeRoots);
 expect(existsSync(typecheckSelectionPathsV1(cache,project.id,selection).incremental)).toBe(true);
 expect(Date.now()-began,"seconds the real check took, queue included").toBeLessThan(limits.budgetMs);
}),policy.budgetMs+60000);
test("the compiler heap follows the declared budget: share of the host, between the declared minimum and maximum",()=>{
 const heap=policy.compiler.heap;
 expect(typecheckHeapMegabytesV1(policy,1_000_000)).toBe(heap.maximumMegabytes);
 expect(typecheckHeapMegabytesV1(policy,1)).toBe(heap.minimumMegabytes);
 const host=Math.floor((heap.minimumMegabytes+heap.maximumMegabytes)/2/heap.hostShare);
 expect(typecheckHeapMegabytesV1(policy,host)).toBe(Math.floor(host*heap.hostShare));
});

const S="🧰️framework/🛍️products/🦑️repo/🔨️modules/🖥️server";
test("AMBIENT LAW policy: every ambient declaration exists, names known projects, and the Next.js modules are routed to their own project while the coordinator builder, its tests and its scripts stay out of it",()=>{
 const ids=new Set([...policy.projects.map(project=>project.id),policy.fallback.id]);
 expect(ids.size).toBe(policy.projects.length+1);
 expect(policy.projects[0]!.id).toBe("library");
 for(const entry of policy.ambient){expect(existsSync(join(root,entry.declaration)),entry.declaration).toBe(true);for(const id of entry.projects)expect(ids.has(id),id).toBe(true);}
 const next=policy.ambient.find(entry=>entry.id==="next")!;
 expect(next.projects).toEqual(["server-next"]);
 expect(typecheckProjectOfV1(S+"/🎛️coordinator/🎫️ticket/🟦️.ts").id).toBe("server-next");
 expect(typecheckProjectOfV1(S+"/📚️library/🔌️ports/🟦️.ts").id).toBe("server-next");
 expect(typecheckProjectOfV1(S+"/🎛️coordinator/📦️packages/🟦️typescript/app/api/v1/health/route.ts").id).toBe("server-next");
 expect(typecheckProjectOfV1(S+"/🎛️coordinator/🏗️builder/🛤️task-routes/🟦️.ts").id).toBe("server-build");
 expect(typecheckProjectOfV1(S+"/🎛️coordinator/📦️packages/🟦️typescript/📜️script.ts").id).toBe("server-build");
 expect(typecheckProjectOfV1(S+"/🎛️coordinator/🧪️tests/🔬️schema/🟦️.ts").id).toBe("server-build");
 expect(typecheckProjectOfV1(policy.projects[0]!.roots[0]+"/🏗️build/🟦️.ts").id).toBe("library");
});

test("AMBIENT LAW programs: no program that `repo typecheck` composes for the product (the build library, the CLI workspace, the server build tooling) and is not allowed to load an ambient-global package reads its global declaration, and the allowed program does",scratch(async directory=>{
 const product="🧰️framework/🛍️products/🦑️repo",plan=planTypecheckV1(root,resolveTypecheckPathsV1(root,root,[product]),{noImporters:true},directory);
 const programFiles=(id:string,project:Readonly<{id:string;tsconfig:string}>,files:readonly string[])=>new Promise<string[]>(finish=>{
  const configuration=join(directory,id+".law.tsconfig.json");
  writeFileSync(configuration,typecheckConfigurationV1(root,project,files,directory));
  const child=spawn("node",[join(root,policy.compiler.script),"-p",configuration,"--listFilesOnly"],{cwd:root,stdio:["ignore","pipe","pipe"],env:{...process.env,NO_COLOR:"1",NODE_OPTIONS:"--max-old-space-size="+typecheckHeapMegabytesV1(policy)}});
  let out="",err="";
  child.stdout.on("data",chunk=>{out+=chunk;});
  child.stderr.on("data",chunk=>{err+=chunk;});
  child.on("close",status=>{expect(status,id+" "+err+out.split(/\r?\n/u).slice(0,20).join("\n")).toBe(0);finish(out.split(/\r?\n/u).filter(Boolean).map(file=>relative(root,file).split("\\").join("/")));});
 });
 expect([...plan.groups.keys()].sort()).toEqual([...policy.projects.map(row=>row.id),policy.fallback.id].sort());
 for(const [id,group] of plan.groups){
  const files=await programFiles(id,group.project,group.files);
  for(const entry of policy.ambient)expect(files.some(file=>file.endsWith("/"+entry.declaration)),`${id} loads ${entry.declaration}`).toBe(entry.projects.includes(id));
 }
}),600000);

test("a missing compiler is restored through the ensure port with progress in the run language, then checked; an unfinished or failed ensure is a typed refusal",scratch(async directory=>{
 write(directory,"lib/a/🟦️.ts","export const a=1;");write(directory,"tsconfig.json","{}");
 const limits=miniPolicy({compiler:{...policy.compiler,script:"node_modules/typescript/lib/tsc.js",typeRoots:"node_modules/@types"}}),touched={check:["lib/a/🟦️.ts"],pairs:[]},options=typecheckArgumentsV1(["lib/a/🟦️.ts"],limits),cache=join(directory,"cache"),lines:string[]=[];
 const run=(ports:object)=>runTypecheckV1(directory,touched,options,"de",{cacheDirectory:cache,compile:compileWith("",0),notice:line=>lines.push(line),...ports},limits);
 expect(((await run({}).catch(error=>error)) as {key:string}).key).toBe("typecheck.compiler.missing");
 let calls=0;
 const healed=await run({ensureCompiler:async()=>{calls++;write(directory,"node_modules/typescript/lib/tsc.js","");}});
 expect(healed.status).toBe("passed");expect(calls).toBe(1);expect(lines.some(line=>line.includes("Abhängigkeiten werden wiederhergestellt"))).toBe(true);
 rmSync(join(directory,"node_modules"),{recursive:true,force:true});
 expect(((await run({ensureCompiler:async()=>{}}).catch(error=>error)) as {key:string}).key).toBe("typecheck.compiler.missing");
 const failed=await run({ensureCompiler:async()=>{throw Error("offline");}}).catch(error=>error) as {key:string;code:string};
 expect(failed.key).toBe("typecheck.compiler.ensure-failed");expect(failed.code).toBe("failed");
}));

test("GENERATED INPUTS: an unresolved import of a generated file names the owner that produces it, from the generator contracts and the wasm package declarations",scratch(async directory=>{
 write(directory,"lib/wasm/📋️project.json",JSON.stringify({name:"@x/wasm-rs",targets:{wasm:{metadata:{semio:{wasmPackageSourceV1:{compileOutputs:[{specifier:"@x/wasm-rs",declarations:"lib/wasm/bindings/x.d.ts"},{specifier:"@x/wasm-rs/bindings.js"}]}}}},test:{}}}));
 write(directory,"lib/plain/📋️project.json",JSON.stringify({name:"@x/plain",targets:{build:{}}}));
 const index={contracts:[{target:"@x/gen:typegen",roots:["lib/shell/🤖️generated"]}],wasm:readWasmProducersV1(directory,miniPolicy({producerRoots:["lib"]}))};
 expect([...index.wasm]).toEqual([["@x/wasm-rs",{target:"@x/wasm-rs:wasm",record:"lib/wasm/.🧾️store/wasm.json",declarations:"lib/wasm/bindings/x.d.ts"}],["@x/wasm-rs/bindings.js",{target:"@x/wasm-rs:wasm",record:"lib/wasm/.🧾️store/wasm.json"}]]);
 const rows=typecheckDiagnosticsV1("lib/shell/🟦️.ts(3,9): error TS2307: Cannot find module './🤖️generated/🟦️.js' or its corresponding type declarations.\nlib/shell/🟦️.ts(4,9): error TS2307: Cannot find module './🤖️generated/🟦️.js' or its corresponding type declarations.\nlib/host/🟦️.ts(9,9): error TS2307: Cannot find module '@x/wasm-rs/bindings.js' or its corresponding type declarations.\nlib/host/🟦️.ts(10,9): error TS2307: Cannot find module 'left-pad' or its corresponding type declarations.\nlib/host/🟦️.ts(11,9): error TS2305: Module has no exported member 'A'.\n",directory,new Set(["lib/shell/🟦️.ts","lib/host/🟦️.ts"]));
 const missing=typecheckMissingModulesV1(rows);
 expect(missing.map(row=>row.specifier)).toEqual(["./🤖️generated/🟦️.js","@x/wasm-rs/bindings.js","left-pad"]);
 expect(typecheckProducersV1(directory,missing,index).map(row=>row.target)).toEqual(["@x/gen:typegen","@x/wasm-rs:wasm"]);
 expect(typecheckProducersV1(directory,[{file:"lib/shell/🟦️.ts",specifier:"./🤖️unowned/🟦️.js"}],index)).toEqual([]);
 const owned=typecheckProducersV1(directory,[{file:"lib/host/🟦️.ts",specifier:"@x/wasm-rs"}],index);
 expect(typecheckPendingTargetsV1(directory,owned)).toEqual(["@x/wasm-rs:wasm"]);
 expect((await typecheckResolveDeclarationsV1(directory,owned)).paths).toEqual({});
 write(directory,"lib/wasm/bindings/x.d.ts","export {};");
 expect((await typecheckResolveDeclarationsV1(directory,owned)).paths).toEqual({"@x/wasm-rs":[join(directory,"lib/wasm/bindings/x.d.ts")]});
 expect(typecheckPendingTargetsV1(directory,owned)).toEqual([]);
 rmSync(join(directory,"lib/wasm/bindings"),{recursive:true,force:true});
 expect(typecheckPendingTargetsV1(directory,owned)).toEqual(["@x/wasm-rs:wasm"]);
 write(directory,"lib/wasm/.🧾️store/wasm.json",JSON.stringify({entries:[{path:"store/p1",kind:"directory"}]}));write(directory,"store/p1/x.d.ts","export {};");
 expect(typecheckPendingTargetsV1(directory,owned)).toEqual([]);
 expect((await typecheckResolveDeclarationsV1(directory,owned)).paths).toEqual({"@x/wasm-rs":[join(directory,"store/p1/x.d.ts")]});
 write(directory,"lib/wasm/bindings/x.d.ts","export {};");
 expect(JSON.parse(typecheckConfigurationV1(directory,{id:"mini",tsconfig:"tsconfig.json"},["lib/a/🟦️.ts"],join(directory,"cache"),miniPolicy(),(await typecheckResolveDeclarationsV1(directory,owned)).paths)).compilerOptions.paths).toEqual({"@x/wasm-rs":[join(directory,"lib/wasm/bindings/x.d.ts")]});
 expect(JSON.parse(typecheckConfigurationV1(directory,{id:"mini",tsconfig:"tsconfig.json"},["lib/a/🟦️.ts"],join(directory,"cache"),miniPolicy())).compilerOptions.paths).toBeUndefined();
}));
test("GENERATED INPUTS: a managed Wasm declaration requires its current owner and exact sealed package",isolated(async temporary=>{
 const directory=realpathSync(temporary);
 const {createHash}=await import("node:crypto");
 const {encodeStoreReceiptV1,observeStoreContentV1}=await import("../../🧾️store-receipt/🟨️.mjs");
 const fixture=JSON.parse(readFileSync(join(import.meta.dir,"🧫️fixtures/managed-wasm-declaration.json"),"utf8"));
 const {sourceOwner,file}=fixture.membership,specifier=fixture.packageName,target=specifier+":wasm",record=sourceOwner+"/.🧾️store/wasm.json";
 const declaration=sourceOwner+"/dist/"+file,buildMode=fixture.mode,packageHash=createHash("sha256").update(sourceOwner).digest("hex").slice(0,24);
 const product=".cache/b/p/m/browser/"+buildMode+"/wasm-packages/"+packageHash;
 const producer={specifier,file:"lib/host/🟦️.ts",target,declarations:declaration,record,managedDeclaration:fixture.membership};
 const validate=new Ajv({strict:true}).compile({definitions:observations.definitions,$ref:"#/definitions/WasmProducer"});
 expect(validate({specifier,target,record,declarations:declaration,managedDeclaration:fixture.membership})).toBe(true);
 write(directory,declaration,fixture.checkoutDeclaration);
 expect(typecheckPendingTargetsV1(directory,[producer])).toEqual([target]);
 for(const {mutation,usable} of fixture.cases){
  const selected=mutation==="outside"?"outside/wasm":product;
  write(directory,selected+"/"+file,fixture.publishedDeclaration);
  write(directory,selected+"/package.json",JSON.stringify({
   name:specifier,type:"module",version:"0.1.0",types:file,
   files:mutation==="unlisted"?["foreign.d.ts"]:[file],
   semioWasmOwner:{version:1,sourceOwner,mode:mutation==="mode"?"release":buildMode},
  }));
  const entry=await observeStoreContentV1(directory,join(directory,selected));
  write(directory,record,encodeStoreReceiptV1({version:1,project:mutation==="identity"?"@foreign/wasm":specifier,target:"wasm",links:[],entries:[entry]}));
  if(mutation==="declaration")write(directory,selected+"/"+file,fixture.checkoutDeclaration);
  const input=mutation==="traversal"?{...producer,managedDeclaration:{sourceOwner,file:"../"+file}}:producer;
  if(!usable){await expect(typecheckResolveDeclarationsV1(directory,[input],directory,buildMode)).rejects.toThrow();continue;}
  const resolution=await typecheckResolveDeclarationsV1(directory,[input],directory,buildMode),{paths}=resolution;
  expect(paths).toEqual({[specifier]:[join(directory,product,file)]});
  write(directory,producer.file,'import {generation} from "'+specifier+'"; export const checked: "managed" = generation;');
  const program=ts.createProgram([join(directory,producer.file)],{module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,paths:{[specifier]:[...paths[specifier]!]},types:[],noLib:true});
  expect(program.getSemanticDiagnostics().map(row=>row.code)).toEqual([]);
  await resolution.recheck();
  write(directory,selected+"/"+file,fixture.checkoutDeclaration);
  await expect(resolution.recheck()).rejects.toThrow();
 }
}));

test("GENERATED INPUTS: a compile that misses a generated input has it produced through the port and is compiled once more; a failing producer is a typed refusal",scratch(async directory=>{
 write(directory,"lib/a/🟦️.ts","import \"./🤖️generated/🟦️.js\";export const a=1;");write(directory,"node_modules/typescript/lib/tsc.js","");write(directory,"tsconfig.json","{}");
 const limits=miniPolicy({compiler:{...policy.compiler,script:"node_modules/typescript/lib/tsc.js",typeRoots:"node_modules/@types"}}),touched={check:["lib/a/🟦️.ts"],pairs:[]},options=typecheckArgumentsV1(["lib/a/🟦️.ts"],limits),cache=join(directory,"cache"),lines:string[]=[],produced:string[]=[];
 const index={contracts:[{target:"@x/gen:typegen",roots:["lib/a/🤖️generated"]}],wasm:new Map<string,{target:string}>()};
 let compiles=0;
 const compile:TypecheckCompileV1=async request=>{if(request.listOnly===true)return{status:0,output:""};compiles++;return produced.length?{status:0,output:""}:{status:2,output:"lib/a/🟦️.ts(1,8): error TS2307: Cannot find module './🤖️generated/🟦️.js' or its corresponding type declarations.\n"};};
 const ports=(more:object={})=>({cacheDirectory:cache,compile,notice:(line:string)=>lines.push(line),producerIndex:index,...more});
 const bare=await runTypecheckV1(directory,touched,options,"en",ports(),limits);
 expect([bare.status,bare.errors,compiles]).toEqual(["failed",1,1]);
 const healed=await runTypecheckV1(directory,touched,options,"de",ports({produceInputs:async(targets:readonly string[])=>{produced.push(...targets);}}),limits);
 expect([healed.status,healed.errors,compiles,produced]).toEqual(["passed",0,3,["@x/gen:typegen"]]);
 expect(lines.some(line=>line.includes("erzeuge 1 generierte Eingaben")&&line.includes("@x/gen:typegen"))).toBe(true);
 produced.length=0;
 const failed=await runTypecheckV1(directory,touched,options,"en",ports({produceInputs:async()=>{throw Error("typegen exploded");}}),limits).catch(error=>error) as {key:string;code:string};
 expect([failed.key,failed.code]).toEqual(["typecheck.generate.failed","failed"]);
 const quick={...limits,staleRefreshMs:1000},hung=await runTypecheckV1(directory,touched,options,"en",ports({produceInputs:(_targets:readonly string[],signal?:AbortSignal)=>new Promise<void>((_accept,reject)=>{signal?.addEventListener("abort",()=>reject(Error("stopped")));})}),quick).catch(error=>error) as {key:string;code:string;values:{reason:string}};
 expect([hung.key,hung.code,hung.values.reason]).toEqual(["typecheck.generate.failed","failed","no answer within 1 s"]);
}));

test("GENERATED INPUTS: a failing source that imports a generated output has its owner asked; a run that regenerated the output is compiled once more, one that left it alone is not",scratch(async directory=>{
 write(directory,"lib/a/🟦️.ts","import {x} from \"../gen/🟦️.ts\";export const a=x;");write(directory,"lib/b/🟦️.ts","import {y} from \"../other/🟦️.ts\";export const b=y;");
 write(directory,"lib/gen/🟦️.ts","export const x=0;");write(directory,"node_modules/typescript/lib/tsc.js","");write(directory,"tsconfig.json","{}");
 const contracts=[{target:"@x/gen:generate",roots:["lib/gen"]}],stamp=()=>typecheckOutputStampV1(directory,contracts,["@x/gen:generate"]);
 expect(typecheckImportedOwnersV1(directory,["lib/a/🟦️.ts","lib/b/🟦️.ts"],contracts)).toEqual(["@x/gen:generate"]);
 expect(typecheckImportedOwnersV1(directory,["lib/a/🟦️.ts"],contracts,["@x/gen:generate"])).toEqual([]);
 expect(typecheckImportedOwnersV1(directory,["lib/b/🟦️.ts","lib/missing/🟦️.ts"],contracts)).toEqual([]);
 const before=stamp();write(directory,"lib/gen/🟦️.ts","export const x=0;export const z=1;");expect(stamp()).not.toBe(before);
 const limits=miniPolicy({compiler:{...policy.compiler,script:"node_modules/typescript/lib/tsc.js",typeRoots:"node_modules/@types"}}),touched={check:["lib/a/🟦️.ts"],pairs:[]},options=typecheckArgumentsV1(["lib/a/🟦️.ts"],limits),cache=join(directory,"cache"),lines:string[]=[],asked:string[][]=[];
 let regenerated=false,compiles=0;
 const compile:TypecheckCompileV1=async request=>{if(request.listOnly===true)return{status:0,output:""};compiles++;return regenerated?{status:0,output:""}:{status:2,output:"lib/a/🟦️.ts(1,9): error TS2305: Module has no exported member 'x'.\n"};};
 const run=(produce:(targets:readonly string[])=>Promise<void>,language:"en"|"de"="en")=>runTypecheckV1(directory,touched,options,language,{cacheDirectory:cache,compile,notice:line=>lines.push(line),producerIndex:{contracts,wasm:new Map()},produceInputs:async targets=>{asked.push([...targets]);await produce(targets);}},limits);
 const unchanged=await run(async()=>{});
 expect([unchanged.status,unchanged.errors,compiles,asked]).toEqual(["failed",1,1,[["@x/gen:generate"]]]);
 const healed=await run(async()=>{regenerated=true;write(directory,"lib/gen/🟦️.ts","export const x=0;export const w=2;");},"de");
 expect([healed.status,healed.errors,compiles]).toEqual(["passed",0,3]);
 expect(lines.some(line=>line.includes("veraltet")&&line.includes("@x/gen:generate"))).toBe(true); regenerated=false;
 const broken=await run(async()=>{throw Error("graph service stalled");});
 expect([broken.status,broken.errors,broken.unrefreshed,compiles]).toEqual(["failed",1,["@x/gen:generate"],4]);
}));

test("the neutral WASM project discovery vectors match the TypeScript registry and Ajv",scratch(async directory=>{
 for(const row of wasmProducers.projects)write(directory,row.directory+"/📋️project.json",JSON.stringify(row.project));
 const ajv=new Ajv(),validate=ajv.compile({$ref:"#/definitions/WasmProducer",definitions:observations.definitions});
 const registry=readWasmProducersV1(directory,miniPolicy({producerRoots:wasmProducers.roots,skipDirectories:wasmProducers.skip}));
 const actual=[...registry].map(([specifier,row])=>({specifier,...row}));
 for(const row of actual)expect(validate(row)).toBe(true);
 expect(actual).toEqual(wasmProducers.expected);
}));
test("the neutral physical observation vectors match the TypeScript filesystem and Ajv",scratch(async directory=>{
 const schemaOf=(name:string)=>({$ref:"#/definitions/"+name,definitions:observations.definitions});
 const ajv=new Ajv(),candidate=ajv.compile(schemaOf("Candidate")),staleRow=ajv.compile(schemaOf("Stale"));
 for(const row of observationVectors.candidates)expect(candidate(row)).toBe(true);
 const directories=new Set<string>();
 for(const file of observationVectors.files){
  write(directory,file.path,"");
  const path=join(directory,file.path),time=new Date(file.modifiedMs);
  utimesSync(path,time,time);
  for(let parent=dirname(path);parent!==directory;parent=dirname(parent))directories.add(parent);
 }
 const time=new Date(observationVectors.directoriesModifiedMs);
 for(const parent of [...directories,directory])utimesSync(parent,time,time);
 const contracts=observationVectors.candidates.map(row=>({target:row.target,roots:row.roots,inputs:row.patterns}));
 const actual=await typecheckStaleTargetsV1(directory,{contracts,sourcesOf:(root,row)=>{
  const source=observationVectors.candidates.find(candidate=>candidate.target===row.target)!;
  return [...typecheckPatternFilesV1(root,source.patterns,true),...source.sources.map(file=>join(root,file))];
 }},Object.fromEntries(observationVectors.candidates.map(row=>[row.target,row.asked])));
 for(const row of actual)expect(staleRow(row)).toBe(true);
 expect(actual).toEqual(observationVectors.stale);
 const stamp=observationVectors.stamp;
 expect(typecheckOutputStampV1(directory,[{target:"stamp",roots:stamp.roots}],["stamp"])).toBe(stamp.count+":"+stamp.newest);
}));
test("STALENESS: only generated files read by the compiler contribute their age",scratch(async directory=>{
 const vector=observationVectors.program;
 for(const {path,modifiedMs} of observationVectors.files){
  write(directory,path,"");
  const time=new Date(modifiedMs);
  utimesSync(join(directory,path),time,time);
 }
 const contracts=[{target:"typescript:generate",roots:vector.outputRoots}],list=(files:readonly string[])=>files.map(path=>join(directory,path)).join("\n");
 const read=typecheckProgramOutputsV1(directory,list(vector.listed),contracts);
 expect(read.map(row=>({target:row.target,files:row.roots}))).toEqual(vector.selected);
 const stale=(selected:typeof read)=>typecheckStaleTargetsV1(directory,{contracts:selected,sourcesOf:()=>[join(directory,vector.input)]});
 expect(await stale(read)).toEqual([]);
 const consumedOld=typecheckProgramOutputsV1(directory,list([...vector.listed,vector.staleWhenRead]),contracts);
 expect(await stale(consumedOld)).toEqual([{target:"typescript:generate",newestInput:2000}]);
}));
test("STALENESS: an output older than the declared inputs or the sources a cargo generator reads is stale, once per input change; the real manifest generator reads the window-engagement source",scratch(async directory=>{
 const old=new Date(Date.now()-60_000),fresh=new Date();
 write(directory,"gen/out/🟦️.ts","export {};");write(directory,"src/a/🦀️.rs","");write(directory,"src/b/🦀️.rs","");
 utimesSync(join(directory,"gen/out/🟦️.ts"),old,old);utimesSync(join(directory,"src/a/🦀️.rs"),new Date(old.getTime()-1000),new Date(old.getTime()-1000));utimesSync(join(directory,"src/b/🦀️.rs"),new Date(old.getTime()-1000),new Date(old.getTime()-1000));
 const contracts=[{target:"@x/gen:generate",roots:["gen/out"],inputs:["src/a/🦀️.rs"]}],read=(files:readonly string[])=>({contracts,sourcesOf:async()=>files.map(file=>join(directory,file))});
 expect(await typecheckStaleTargetsV1(directory,read(["src/a/🦀️.rs","src/b/🦀️.rs"]))).toEqual([]);
 utimesSync(join(directory,"src/b/🦀️.rs"),fresh,fresh);
 expect(await typecheckStaleTargetsV1(directory,read(["src/a/🦀️.rs"]))).toEqual([]);
 const stale=await typecheckStaleTargetsV1(directory,read(["src/a/🦀️.rs","src/b/🦀️.rs"]));
 expect(stale.map(row=>row.target)).toEqual(["@x/gen:generate"]);
 expect(await typecheckStaleTargetsV1(directory,read(["src/a/🦀️.rs","src/b/🦀️.rs"]),{"@x/gen:generate":stale[0]!.newestInput})).toEqual([]);
 utimesSync(join(directory,"gen/out/🟦️.ts"),new Date(Date.now()+5000),new Date(Date.now()+5000));
 expect(await typecheckStaleTargetsV1(directory,read(["src/a/🦀️.rs","src/b/🦀️.rs"]))).toEqual([]);
 const declared=await typecheckStaleTargetsV1(directory,{contracts:[{target:"@x/gen:generate",roots:["gen/out"],inputs:["src/**/🦀️.rs"]}]});
 expect(declared).toEqual([]);
 expect(typecheckPatternFilesV1(directory,["src/**/🦀️.rs","src/*/🦀️.rs","src/zz/*.rs"]).map(path=>path.slice(directory.length+1)).sort()).toEqual(["src/a/🦀️.rs","src/a/🦀️.rs","src/b/🦀️.rs","src/b/🦀️.rs"]);
 const cache=join(directory,"cache");writeAskedOwnersV1(cache,[{target:"t",newestInput:5}]);writeAskedOwnersV1(cache,[{target:"u",newestInput:7}]);
 expect(readAskedOwnersV1(cache)).toEqual({t:5,u:7});expect(readAskedOwnersV1(join(directory,"nothing"))).toEqual({});
}));
test("STALENESS: a stale output is asked before the compile, once, and the compile follows the regeneration",scratch(async directory=>{
 write(directory,"lib/a/🟦️.ts","export const a=1;");write(directory,"node_modules/typescript/lib/tsc.js","");write(directory,"tsconfig.json","{}");write(directory,"gen/🟦️.ts","export {};");write(directory,"src/🦀️.rs","");
 const old=new Date(Date.now()-60_000);utimesSync(join(directory,"gen/🟦️.ts"),old,old);
 const limits=miniPolicy({compiler:{...policy.compiler,script:"node_modules/typescript/lib/tsc.js",typeRoots:"node_modules/@types"}}),touched={check:["lib/a/🟦️.ts"],pairs:[]},options=typecheckArgumentsV1(["lib/a/🟦️.ts"],limits),cache=join(directory,"cache"),lines:string[]=[],asked:string[][]=[],order:string[]=[];
 const index={contracts:[{target:"@x/gen:generate",roots:["gen"]},{target:"@x/unread:generate",roots:["unread"]}],wasm:new Map<string,never>(),sourcesOf:async()=>[join(directory,"src/🦀️.rs")]};
 write(directory,"unread/🟦️.ts","export {};");utimesSync(join(directory,"unread/🟦️.ts"),old,old);
 expect(typecheckProgramOutputsV1(directory,join(directory,"gen/🟦️.ts")+"\n/elsewhere/x.ts\n",index.contracts).map(row=>row.target)).toEqual(["@x/gen:generate"]);
 const run=()=>runTypecheckV1(directory,touched,options,"en",{cacheDirectory:cache,compile:async request=>{if(request.listOnly===true)return{status:0,output:join(directory,"gen/🟦️.ts")+"\n"+join(directory,"lib/a/🟦️.ts")+"\n"};order.push("compile");return{status:0,output:""};},notice:line=>lines.push(line),producerIndex:index,produceInputs:async (targets,_signal,settled)=>{order.push("ask");asked.push([...targets]);for(const target of targets)settled?.(target);}},limits);
 expect((await run()).status).toBe("passed");
 expect(order).toEqual(["ask","compile"]);expect(asked).toEqual([["@x/gen:generate"]]);expect(lines.some(line=>line.includes("older than their inputs"))).toBe(true);
 await run();expect(asked).toHaveLength(1);
 rmSync(cache,{recursive:true,force:true});utimesSync(join(directory,"gen/🟦️.ts"),old,old);
 const compile:TypecheckCompileV1=async request=>{
  if(request.listOnly===true)return{status:0,output:join(directory,"gen/🟦️.ts")};
  order.push("compile");
  return{status:0,output:""};
 };
 const producerFailure={
  cacheDirectory:cache,compile,producerIndex:index,
  produceInputs:async()=>{throw Error("graph service timeout");},
 };
 const broken=await runTypecheckV1(directory,touched,options,"en",producerFailure,limits).catch(error=>error);
 expect(broken).toMatchObject({status:"passed",errors:0,unrefreshed:["@x/gen:generate"]});
 const output:string[]=[],stderr:string[]=[];
 const command=(produceInputs:(targets:readonly string[],signal?:AbortSignal)=>Promise<void>)=>
  runTypecheckCliV1(directory,["--local","--json","lib/a/🟦️.ts"],{SEMIO_LANGUAGE:"en"},
   line=>output.push(line),{directory,notice:line=>stderr.push(line),run:{...producerFailure,produceInputs}});
 expect(await command(producerFailure.produceInputs)).toBe(0);
 expect(JSON.parse(output.join("\n"))).toMatchObject({status:"passed",errors:0,unrefreshed:["@x/gen:generate"]});
 expect(stderr.join("\n")).toContain("graph service timeout");

 output.length=0;const beforeCancel=order.length;
 const termListeners=process.listeners("SIGTERM");
 expect(await command(async (_targets,signal)=>{
  expect(signal).toBeDefined();
  const added=process.listeners("SIGTERM").filter(listener=>!termListeners.includes(listener));
  expect(added).toHaveLength(1);
  added[0]!("SIGTERM");
  expect(signal?.aborted).toBe(true);
 })).toBe(2);
 expect(output).toEqual([]);
 expect(stderr.at(-1)).toContain("cancelled");
 expect(process.listeners("SIGTERM")).toEqual(termListeners);
 expect(order).toHaveLength(beforeCancel);
 expect(readAskedOwnersV1(cache)).toEqual({});
}));
test("STALENESS: settled owner survives a later failed or cancelled producer",scratch(async directory=>{
 write(directory,"lib/a/🟦️.ts","export {};");write(directory,"node_modules/typescript/lib/tsc.js","");write(directory,"tsconfig.json","{}");write(directory,"src/🦀️.rs","");
 const targets=["a:build","b:build","c:build"],old=new Date(Date.now()-60000),contracts=targets.map((target,i)=>{const dir="gen/"+i;write(directory,dir+"/🟦️.ts","export {};");utimesSync(join(directory,dir,"🟦️.ts"),old,old);return{target,roots:[dir]};});
 const limits=miniPolicy({compiler:{...policy.compiler,script:"node_modules/typescript/lib/tsc.js",typeRoots:"node_modules/@types"}}),touched={check:["lib/a/🟦️.ts"],pairs:[]},options=typecheckArgumentsV1(["lib/a/🟦️.ts"],limits),cache=join(directory,"cache"),index={contracts,wasm:new Map<string,never>(),sourcesOf:async()=>[join(directory,"src/🦀️.rs")]},asked:string[][]=[];
 const compile:TypecheckCompileV1=async request=>({status:0,output:request.listOnly?contracts.map(row=>join(directory,row.roots[0]!,"🟦️.ts")).join("\n"):""});
 const run=(produce:NonNullable<TypecheckPortsV1["produceInputs"]>,signal?:AbortSignal)=>runTypecheckV1(directory,touched,options,"en",{cacheDirectory:cache,compile,producerIndex:index,produceInputs:produce,signal},limits);
 await expect(run(async (selected,_signal,settled)=>{asked.push([...selected]);settled?.(selected[0]!);throw Error("second owner failed");})).resolves.toMatchObject({status:"passed",errors:0,unrefreshed:targets.slice(1)});
 expect(Object.keys(readAskedOwnersV1(cache))).toEqual([targets[0]]);
 await expect(run(async (selected,_signal,settled)=>{asked.push([...selected]);for(const target of selected)settled?.(target);})).resolves.toMatchObject({status:"passed"});
 expect(asked).toEqual([targets,targets.slice(1)]);
 rmSync(cache,{recursive:true,force:true});const stop=new AbortController();
 await expect(run(async (selected,_signal,settled)=>{settled?.(selected[0]!);stop.abort();},stop.signal)).rejects.toMatchObject({key:"typecheck.cancelled"});
 expect(Object.keys(readAskedOwnersV1(cache))).toEqual([targets[0]]);
 rmSync(cache,{recursive:true,force:true});await expect(run(async()=>{})).resolves.toMatchObject({status:"passed",errors:0,unrefreshed:targets});expect(readAskedOwnersV1(cache)).toEqual({});
}));
test("STALENESS: a refresh of stale outputs that outlives its bound is cancelled and the compile counts against the outputs that exist, reported as not refreshed",scratch(async directory=>{
 write(directory,"lib/a/🟦️.ts","export const a:number=\"x\";");write(directory,"node_modules/typescript/lib/tsc.js","");write(directory,"tsconfig.json","{}");write(directory,"gen/🟦️.ts","export {};");write(directory,"src/🦀️.rs","");
 const old=new Date(Date.now()-60_000);utimesSync(join(directory,"gen/🟦️.ts"),old,old);
 const limits=miniPolicy({staleRefreshMs:50,compiler:{...policy.compiler,script:"node_modules/typescript/lib/tsc.js",typeRoots:"node_modules/@types"}}),touched={check:["lib/a/🟦️.ts"],pairs:[]},options=typecheckArgumentsV1(["lib/a/🟦️.ts"],limits),cache=join(directory,"cache"),lines:string[]=[],compiled:string[]=[];
 const index={contracts:[{target:"@x/gen:generate",roots:["gen"]}],wasm:new Map<string,never>(),sourcesOf:async()=>[join(directory,"src/🦀️.rs")]};
 const compile:TypecheckCompileV1=async request=>{if(request.listOnly===true)return{status:0,output:join(directory,"gen/🟦️.ts")+"\n"+join(directory,"lib/a/🟦️.ts")+"\n"};compiled.push("compile");return{status:2,output:"lib/a/🟦️.ts(1,24): error TS2322: Type 'string' is not assignable to type 'number'.\n"};};
 let cancelled=false;
 const hang:NonNullable<TypecheckPortsV1["produceInputs"]>=(_targets,signal)=>new Promise((_accept,reject)=>{signal?.addEventListener("abort",()=>{cancelled=true;reject(Error("stopped"));});});
 const started=Date.now(),result=await runTypecheckV1(directory,touched,options,"de",{cacheDirectory:cache,compile,notice:line=>lines.push(line),producerIndex:index,produceInputs:hang},limits);
 expect(Date.now()-started).toBeLessThan(5000);
 expect([result.status,result.errors,result.unrefreshed,cancelled,compiled]).toEqual(["failed",1,["@x/gen:generate"],true,["compile"]]);
 expect(lines.some(line=>line.includes("nicht aktualisiert")&&line.includes("@x/gen:generate"))).toBe(true);
 expect(readAskedOwnersV1(cache)).toEqual({});
 const text=renderTypecheckResultV1(result,"en");
 expect(text).toContain("@x/gen:generate");
 const user=new AbortController();
 await expect(runTypecheckV1(directory,touched,options,"en",{cacheDirectory:cache,compile,producerIndex:index,produceInputs:async()=>{user.abort();},signal:user.signal},limits)).rejects.toMatchObject({key:"typecheck.cancelled"});
}));
test("the public producer starts the owners in the live checkout, one child for all of them, and settles each",scratch(async directory=>{
 const child=join(directory,"producer.mjs"),receipt=join(directory,"calls.jsonl");
 writeFileSync(child,`import {appendFileSync} from "node:fs";
 const args=process.argv.slice(2);
 appendFileSync(process.env.RECEIPT,JSON.stringify([args,process.cwd(),process.env.SEMIO_SOURCE_SNAPSHOT_ROOT??null,process.env.SEMIO_WORKSPACE_ROOT,process.env.REPO_ROOT])+"\\n");
 if(args.join(" ").includes("--projects=a,b,c")&&process.env.RED==="b"){process.stdout.write("NX   Running target build for 3 projects failed\\n\\nFailed tasks:\\n\\n- b:build\\n");process.exit(1);}`);
 const env={...process.env,RECEIPT:receipt,SEMIO_SOURCE_SNAPSHOT_ROOT:"/old"},settled:string[]=[];
 const command=[process.execPath,child] as const,unknown=()=>new Map<string,ReadonlySet<string>>();
 const calls=()=>readFileSync(receipt,"utf8").trim().split("\n").filter(Boolean).map(line=>JSON.parse(line));
 await produceTypecheckInputsV1(directory,env,["a:build","b:build","c:build"],undefined,target=>settled.push(target),command,undefined,unknown);
 expect(calls()).toEqual([[["run-many","--targets=build","--projects=a,b,c"],realpathSync(directory),null,directory,directory]]);
 expect(settled).toEqual(["a:build","b:build","c:build"]);
 writeFileSync(receipt,"");settled.length=0;
 const failure=await produceTypecheckInputsV1(directory,{...env,RED:"b"},["a:build","b:build","c:build"],undefined,target=>settled.push(target),command,undefined,unknown).then(()=>undefined,error=>error);
 expect(failure.values.target).toBe("b:build");
 expect(settled).toEqual(["a:build","c:build"]);
 writeFileSync(receipt,"");const stop=new AbortController();
 await expect(produceTypecheckInputsV1(directory,env,["a:build","b:build"],stop.signal,()=>stop.abort(),command,undefined,unknown)).rejects.toBeDefined();
 expect(calls()).toHaveLength(1);
 writeFileSync(receipt,"");const assetSettled:string[]=[];
 await produceTypecheckInputsV1(directory,env,["@semio-tech/assets:build"],undefined,target=>assetSettled.push(target),command,directory,unknown);
 expect(calls()).toEqual([[["run","@semio-tech/assets:build"],realpathSync(directory),null,directory,directory]]);
 expect(assetSettled).toEqual(["@semio-tech/assets:build"]);
}));
test("n stale owners of different generators start exactly one child when no unasked task would join, else one per target name",scratch(async directory=>{
 const child=join(directory,"producer.mjs"),receipt=join(directory,"calls.jsonl");
 writeFileSync(child,`import {appendFileSync} from "node:fs";appendFileSync(process.env.RECEIPT,JSON.stringify(process.argv.slice(2))+"\\n");`);
 const env={...process.env,RECEIPT:receipt},command=[process.execPath,child] as const,calls=()=>readFileSync(receipt,"utf8").trim().split("\n").filter(Boolean).map(line=>JSON.parse(line));
 const owners=["x/actor:typegen","x/core:generate","x/contract:generate","x/ui:generate"];
 const own=new Map<string,ReadonlySet<string>>([["x/actor",new Set(["typegen","test"])],["x/core",new Set(["generate","check"])],["x/contract",new Set(["generate"])],["x/ui",new Set(["generate","test"])]]);
 await produceTypecheckInputsV1(directory,env,owners,undefined,undefined,command,undefined,()=>own);
 expect(calls()).toEqual([["run-many","--targets=typegen,generate","--projects=x/actor,x/core,x/contract,x/ui"]]);
 writeFileSync(receipt,"");
 const crossing=new Map(own);crossing.set("x/core",new Set(["generate","typegen"]));
 await produceTypecheckInputsV1(directory,env,owners,undefined,undefined,command,undefined,()=>crossing);
 expect(calls()).toEqual([["run","x/actor:typegen"],["run-many","--targets=generate","--projects=x/core,x/contract,x/ui"]]);
 writeFileSync(receipt,"");
 await produceTypecheckInputsV1(directory,env,owners,undefined,undefined,command,undefined,()=>new Map());
 expect(calls()).toHaveLength(2);
 expect(planProducerBatchesV1(["a:g","a:g"],new Map([["a",new Set(["g"])]]))).toEqual([{owners:["a:g"],arguments:["run","a:g"]}]);
 expect(planProducerBatchesV1([],new Map())).toEqual([]);
 expect(failedProducerOwnersV1("Failed tasks:\n\n- b:g\n",["a:g","b:g"])).toEqual(["b:g"]);
 expect(failedProducerOwnersV1("boom",["a:g","b:g"])).toEqual(["a:g","b:g"]);
 writeFileSync(receipt,"");
 const manifests=readProjectTargetsV1(directory,["lib"],[],new Set(["p"]));
 expect(manifests.size).toBe(0);
}));
test("a failed producer names the first failure of the child and its run folder",scratch(async directory=>{
 const child=join(directory,"producer.mjs"),runs=join(directory,".cache","f","runs");
 writeFileSync(child,`import {mkdirSync} from "node:fs";import {join} from "node:path";
 mkdirSync(join(process.env.RUNS,"20260101T000000000Z-"+process.pid+"-abc123"),{recursive:true});
 process.stderr.write("[implementation] promotion in flight\\nStrict inherited partition admission required\\nlater noise\\n");process.exit(1);`);
 const env={...process.env,RUNS:runs},command=[process.execPath,child] as const;
 const failure=await produceTypecheckInputsV1(directory,env,["a:build"],undefined,undefined,command).then(()=>undefined,error=>error);
 expect(failure.values.first).toBe("Strict inherited partition admission required");
 expect(failure.values.folder).toMatch(/20260101T000000000Z-\d+-abc123$/);
 expect(firstChildFailureLineV1("")).toBe("");
 expect(firstChildFailureLineV1("a\nb\n")).toBe("b");
 expect(childRunFolderV1(directory,undefined)).toBe(runs);
}));
test("STALENESS: recursive catalog membership and grapheme source invalidate the owner",scratch(async directory=>{
 const assets=readGeneratorContractsV1().find(row=>row.target==="@semio-tech/assets:build")!,project=JSON.parse(readFileSync(join(root,"🧰️framework/🔨️modules/🖼️assets/📦️packages/🟦️typescript/📋️project.json"),"utf8"));
 const entry="🧰️framework/📦️packages/🟦️typescript/🪪️identity/🧩️grapheme/🟦️.ts",implementation="🧰️framework/🔨️modules/🪪️identity/🧩️grapheme/🟦️.ts";
 for(const source of [entry,implementation]){expect(assets.inputs).toContain(source);expect(project.namedInputs.default).toContain("{workspaceRoot}/"+source);}
 expect(assets.inputs).toContain("🧰️framework/🔨️modules/🖼️assets/🔣️icons/**/*.svg");expect(assets.inputs).toContain("🧰️framework/🔨️modules/🖼️assets/🌱️metabolism/🔣️icons/**/*.svg");
 const contract={target:"fixture:build",roots:["out"],inputs:["src/**/*.svg","identity/🟦️.ts"]},old=new Date(Date.now()-60000),future=(offset:number)=>new Date(Date.now()+offset);write(directory,"out/x","same");write(directory,"src/deep/x.svg","one");write(directory,"identity/🟦️.ts","one");
 for(const path of ["out/x","src","src/deep","src/deep/x.svg","identity","identity/🟦️.ts"])utimesSync(join(directory,path),old,old);
 expect(await typecheckStaleTargetsV1(directory,{contracts:[contract]})).toEqual([]);
 write(directory,"src/deep/new.svg","new");utimesSync(join(directory,"src/deep"),future(1000),future(1000));const added=await typecheckStaleTargetsV1(directory,{contracts:[contract]});expect(added.map(row=>row.target)).toEqual([contract.target]);
 unlinkSync(join(directory,"src/deep/new.svg"));utimesSync(join(directory,"src/deep"),future(2000),future(2000));const removed=await typecheckStaleTargetsV1(directory,{contracts:[contract]},{[contract.target]:added[0]!.newestInput});expect(removed.map(row=>row.target)).toEqual([contract.target]);
 utimesSync(join(directory,"identity/🟦️.ts"),future(3000),future(3000));expect((await typecheckStaleTargetsV1(directory,{contracts:[contract]},{[contract.target]:removed[0]!.newestInput})).map(row=>row.target)).toEqual([contract.target]);
}));
test("STALENESS: the real manifest generator reads the window-engagement source",async()=>{
 const sources=await cargoGeneratorSourcesV1(root,"🧰️framework/📦️packages/🦀️rust");
 expect(sources.length).toBeGreaterThan(50);
 expect(sources.some(file=>file.endsWith("🖱️ui/📜️declaration/📐️layout/🧭️layout-contract/🤝️window-engagement/🦀️.rs"))).toBe(true);
},120000);

test("native dry-run vectors match the original TypeScript import and project model",scratch(directory=>{
 for(const [file,source] of Object.entries(nativePlan.files))write(directory,file,source);
 for(const row of nativePlan.cases){
  const options=typecheckArgumentsV1(row.args),limits=miniPolicy({limits:{...policy.limits,maximumImporters:row.maximumImporters}});
  const touched=resolveTypecheckPathsV1(directory,directory,options.paths,limits);
  const {groups:_groups,found:_found,direct:_direct,...result}=planTypecheckV1(directory,touched,options,join(directory,"cache"),limits);
  expect(validator("Plan")(row.expected)).toBe(true);
  expect(result).toEqual(row.expected as never);
 }
}));

test("typecheck shares generated owner settlements across frozen lanes of the same checkout",scratch(async directory=>{
 const {default:row}=await import("./generator-lanes.json");
 const live=join(directory,row.live),cache=join(directory,"cache"),environment={SEMIO_LANGUAGE:"en",[policy.cache.variable]:cache,SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT:join(realpathSync(directory),row.live)};
 for(const dir of [live,...row.lanes.map(lane=>join(directory,lane))]){
  write(dir,row.subject,"export {};");
  write(dir,row.generated,"export {};");
  write(dir,row.input,"export {};");
  write(dir,"node_modules/typescript/lib/tsc.js","");
  write(dir,"tsconfig.json","{}");
 }
 const setTime=(file:string,milliseconds:number)=>{const at=new Date(milliseconds);utimesSync(join(live,file),at,at);};
 setTime(dirname(row.input),row.outputModifiedMs);
 setTime(row.input,row.inputModifiedMs);
 setTime(row.generated,row.outputModifiedMs);
 const index={contracts:[{target:row.target,roots:["gen"],inputs:[row.input]}],wasm:new Map<string,never>()};
 let asks=0;
 const run=async(name:string)=>{
  const lane=join(directory,name);
  const status=await runTypecheckCliV1(lane,["--local","--json","--no-importers",row.subject],environment,()=>{},{
   directory:lane,notice:()=>{},run:{producerIndex:index,compile:async request=>({status:0,output:request.listOnly?join(lane,row.generated):""}),
    produceInputs:async(targets,_signal,settled)=>{expect(targets).toEqual([row.target]);asks++;settled?.(row.target);}},
  });
  expect(status).toBe(0);
  return asks;
 };
 const before=[await run(row.lanes[0]!),await run(row.lanes[1]!)];
 setTime(row.input,row.changedInputModifiedMs);
 expect([...before,await run(row.lanes[0]!)]).toEqual(row.expectedCalls);
 const compilerCaches=row.lanes.map(lane=>typecheckCacheDirectoryV1(realpathSync(join(directory,lane)),environment));
 expect(new Set(compilerCaches.filter(dir=>existsSync(dir))).size).toBe(row.expectedCompilerCaches);
 const receipt=join(typecheckCacheDirectoryV1(realpathSync(live),environment),"generated-asked.sqlite");
 const oracle=spawnSync("python3",["-I","-c","import json,sqlite3,sys; db=sqlite3.connect('file:'+sys.argv[1]+'?mode=ro',uri=True); print(json.dumps(dict(db.execute('select target, stamp from settled'))))",receipt],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual({[row.target]:row.changedInputModifiedMs});
}));

test("generator settlement is monotonic across concurrent callers and late completions",scratch(async directory=>{
 const {default:fixture}=await import("./owner-settlements.json");
 const module=join(import.meta.dir,"../🏭️generated-inputs/🟦️.ts");
 const worker="const {writeAskedOwnersV1}=await import(process.argv[1]);writeAskedOwnersV1(process.argv[2],JSON.parse(process.argv[3]));";
 const run=(batch:typeof fixture.batches[number])=>Bun.spawn([process.execPath,"-e",worker,module,directory,JSON.stringify(batch)],{stdout:"ignore",stderr:"inherit"}).exited;
 expect(await Promise.all(fixture.batches.map(run))).toEqual([0,0,0]);
 writeAskedOwnersV1(directory,fixture.batches[0]!);
 expect(readAskedOwnersV1(directory)).toEqual(fixture.expected);
 const oracle=spawnSync("python3",["-I","-c","import json,sys,sqlite3; db=sqlite3.connect(':memory:'); db.execute('create table events(target, stamp)'); db.executemany('insert into events values (?,?)',[(r['target'],r['newestInput']) for batch in json.load(sys.stdin) for r in batch]); print(json.dumps(dict(db.execute('select target,max(stamp) from events group by target'))))"],{input:JSON.stringify(fixture.batches),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(fixture.expected);
}));

test("an unavailable settlement cache leaves the owner eligible for another observation",scratch(directory=>{
 const parent=join(directory,"occupied");
 writeFileSync(parent,"source");
 expect(()=>writeAskedOwnersV1(parent,[{target:"build",newestInput:5}])).not.toThrow();
 expect(readAskedOwnersV1(parent)).toEqual({});
 expect(readFileSync(parent,"utf8")).toBe("source");
}));

test("STALE OUTPUTS: a check that used stale generated outputs as they are passes, names them and says so in both languages",()=>{
 const result={version:1 as const,status:"passed" as const,seconds:1,files:3,importers:1,truncated:false,errors:0,elsewhere:2,drift:[],diagnostics:[],unrefreshed:["@x/gen:generate","@y/gen:typegen"]};
 const en=renderTypecheckResultV1(result,"en"),de=renderTypecheckResultV1(result,"de");
 expect(en).toContain("@x/gen:generate");expect(en).toContain("2 stale generated outputs were used as they are");
 expect(de).toContain("@y/gen:typegen");expect(de).toContain("2 veraltete generierte Ausgaben wurden unverändert verwendet");
 expect(renderTypecheckResultV1({...result,unrefreshed:[]},"en")).not.toContain("stale");
});

test("a producer that prints no progress for the declared stall bound is stopped and named, in both languages, and the declared bound is in the policy",scratch(async directory=>{
 const child=join(directory,"silent.mjs");
 writeFileSync(child,"setInterval(()=>{},1000);");
 const stalled:string[]=[],unknown=()=>new Map<string,ReadonlySet<string>>();
 const failure=await produceTypecheckInputsV1(directory,{...process.env},["a:generate"],undefined,target=>stalled.push(target),[process.execPath,child] as const,undefined,unknown,300).then(()=>undefined,error=>error);
 expect(failure.key).toMatch(/typecheck\.producer-stalled$/u);
 expect(failure.values.target).toBe("a:generate");expect(failure.values.seconds).toBe("0");
 expect(stalled).toEqual([]);
 const texts=JSON.parse(readFileSync(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📖️texts/🔣️.json"),"utf8")) as {messages:Record<string,{en:string;de:string}>};
 const row=texts.messages["typecheck.producer-stalled"];
 expect(row).toBeDefined();
 for(const language of ["en","de"] as const)for(const name of ["target","seconds","last","folder"])expect(row![language],language+" "+name).toContain("{"+name+"}");
 expect(Number.isInteger(policy.producerStallMs)&&policy.producerStallMs>=1000).toBe(true);
 const schemaText=readFileSync(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🧬️schema/🔣️.json"),"utf8");
 expect(schemaText).toContain("producerStallMs");
}),30000);
