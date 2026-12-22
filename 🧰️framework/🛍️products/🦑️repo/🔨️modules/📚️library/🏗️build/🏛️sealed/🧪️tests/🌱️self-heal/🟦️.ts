/** 🌱️ The front door heals a lost dependency store: nothing `repo dependencies ensure` runs imports an installed package eagerly, and a capture without any installed package admits what is only loaded lazily as absent instead of failing as a whole.
 * @see ./🔣️.json the language-agnostic cases
 * @see ../../🌱️eager-closure/🟦️.ts the closure walk under test, with TypeScript's own parser as the oracle */
import{closeSync,cpSync,existsSync,mkdirSync,mkdtempSync,openSync,readFileSync,realpathSync,rmSync,symlinkSync,writeFileSync}from"node:fs";
import{spawnSync}from"node:child_process";
import{createHash}from"node:crypto";
import{isBuiltin}from"node:module";
import{tmpdir}from"node:os";
import{basename,dirname,join}from"node:path";
import{fileURLToPath}from"node:url";
import{expect,test}from"bun:test";
import ts from"typescript";
import{captureNxAuthorizerSourcesV1,censusNxAuthorizerSourcesV1,nxAuthorizerCapturedBytesV1,nxAuthorizerCapturedImportsV1}from"../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts";
import{closureLiteralSitesV1,closurePackageNameV1,closureSpecifierKindV1}from"../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧭️sites/🟦️.ts";
import{nxAuthorizerWorkspaceManifestsV1}from"../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/📦️workspace/🟦️.ts";
import{eagerClosureV1}from"../../🌱️eager-closure/🟦️.ts";
import{buildSourceClosureStreamLoaderV1}from"../../../📥️source/🔏️closure/🟦️.ts";
import{capturedLoaderPrefixV1}from"../../../📥️source/🔏️closure/🍞️bun/🚚️launch/🟨️.mjs";
import corpus from"./🔣️.json";
import{ContentStoreV1,manifestTextV1}from"../../🌳️state/🟦️.ts";

type Member={name:string;directory:string;exports:Record<string,string>};
const root=(()=>{let at=dirname(fileURLToPath(import.meta.url));while(!existsSync(join(at,"go.work"))){const up=dirname(at);if(up===at)throw Error("Workspace root required");at=up;}return at;})();
const prefix="semio-self-heal-",names=(rows:readonly{package:string}[])=>[...new Set(rows.map(row=>row.package))].sort();
const scratch=process.platform==="win32"?tmpdir():"/tmp";
const withDirectory=async<T>(body:(directory:string)=>Promise<T>|T):Promise<T>=>{
 const directory=mkdtempSync(join(scratch,prefix));
 try{return await body(directory);}finally{if(dirname(directory)===scratch&&basename(directory).startsWith(prefix))rmSync(directory,{recursive:true,force:true});}
};
const write=(directory:string,path:string,text:string)=>{mkdirSync(dirname(join(directory,path)),{recursive:true});writeFileSync(join(directory,path),text);};
const fixture=(directory:string,files:Readonly<Record<string,string|undefined>>,members:readonly Member[]=[])=>{
 write(directory,"package.json",JSON.stringify({name:"fixture",private:true,workspaces:members.map(member=>member.directory)}));
 for(const member of members)write(directory,member.directory+"/package.json",JSON.stringify({name:member.name,private:true,exports:member.exports}));
 for(const[path,text]of Object.entries(files))if(text!==undefined)write(directory,path,text);
};
const oracleV1=(path:string,source:string)=>{
 const file=ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true,/\.[cm]?js$/u.test(path)?ts.ScriptKind.JS:ts.ScriptKind.TS),eager=new Set<string>(),lazy=new Set<string>();
 const erased=(bindings:ts.NamedImportBindings|ts.NamedExportBindings|undefined,named:boolean)=>bindings!==undefined&&(ts.isNamedImports(bindings)||ts.isNamedExports(bindings))&&bindings.elements.length>0&&bindings.elements.every(element=>element.isTypeOnly)&&!named;
 const visit=(node:ts.Node):void=>{
  if(ts.isImportDeclaration(node)&&ts.isStringLiteral(node.moduleSpecifier)){const clause=node.importClause;if(!clause||!(clause.isTypeOnly||erased(clause.namedBindings,clause.name!==undefined)))eager.add(node.moduleSpecifier.text);}
  else if(ts.isExportDeclaration(node)&&node.moduleSpecifier&&ts.isStringLiteral(node.moduleSpecifier)){if(!(node.isTypeOnly||erased(node.exportClause,false)))eager.add(node.moduleSpecifier.text);}
  else if(ts.isImportEqualsDeclaration(node)&&ts.isExternalModuleReference(node.moduleReference)&&ts.isStringLiteral(node.moduleReference.expression)&&!node.isTypeOnly)eager.add(node.moduleReference.expression.text);
  else if(ts.isCallExpression(node)&&node.arguments.length===1&&ts.isStringLiteralLike(node.arguments[0]!)){const text=(node.arguments[0] as ts.StringLiteralLike).text;if(node.expression.kind===ts.SyntaxKind.ImportKeyword)lazy.add(text);else if(ts.isIdentifier(node.expression)&&node.expression.text==="require")eager.add(text);}
  ts.forEachChild(node,visit);
 };
 visit(file);
 const bare=(set:Set<string>)=>[...set].filter(specifier=>closureSpecifierKindV1(specifier)==="package"&&!isBuiltin(specifier)).map(closurePackageNameV1);
 return{eager:[...new Set(bare(eager))].sort(),lazy:[...new Set(bare(lazy))].sort()};
};
const oursV1=(path:string,source:string)=>{
 const sites=closureLiteralSitesV1(path,source).filter(site=>!site.lenient&&closureSpecifierKindV1(site.specifier)==="package"&&!isBuiltin(site.specifier));
 const pick=(dynamic:boolean)=>[...new Set(sites.filter(site=>(site.kind==="dynamic")===dynamic).map(site=>closurePackageNameV1(site.specifier)))].sort();
 return{eager:pick(false),lazy:pick(true)};
};

for(const row of corpus.cases)test("closure case "+row.id+" lists exactly its eager and lazy installed packages and agrees with TypeScript's parser",()=>withDirectory(directory=>{
 fixture(directory,row.files,(row as{members?:Member[]}).members??[]);
 expect(names(eagerClosureV1(directory,row.entries).installed)).toEqual(row.eager);
 expect(names(eagerClosureV1(directory,row.entries,{lazy:true}).installed)).toEqual(row.lazy);
 for(const[path,text]of Object.entries(row.files)){if(!/\.[cm]?[jt]s$/u.test(path))continue;const ours=oursV1(path,text),oracle=oracleV1(path,text);expect({path,ours:ours.eager}).toEqual({path,ours:oracle.eager});expect({path,ours:ours.lazy.filter(name=>!oracle.eager.includes(name))}).toEqual({path,ours:oracle.lazy.filter(name=>!oracle.eager.includes(name))});}
}));

test("the front door closure of repo dependencies ensure imports no installed package eagerly",()=>{
 const closure=eagerClosureV1(root,corpus.frontDoor.entries);
 expect(closure.files.length).toBeGreaterThan(1000);
 expect(closure.installed.map(row=>row.package+" <- "+row.chain.join(" <- "))).toEqual([]);
});

test("our eager and lazy import sites agree with TypeScript's parser on every module the front door loads",()=>{
 const files=eagerClosureV1(root,corpus.frontDoor.entries,{lazy:true}).files.filter(path=>/\.[cm]?[jt]s$/u.test(path)),differences:unknown[]=[];
 for(const path of files){const text=readFileSync(join(root,path),"utf8").replace(/^#![^\r\n]*/u,""),ours=oursV1(path,text),oracle=oracleV1(path,text);if(JSON.stringify(ours.eager)!==JSON.stringify(oracle.eager))differences.push({path,ours:ours.eager,oracle:oracle.eager});}
 expect(differences).toEqual([]);
},120000);

for(const row of corpus.capture.cases)test("capture case "+row.id,()=>withDirectory(async directory=>{
 fixture(directory,row.files);mkdirSync(join(directory,"node_modules"),{recursive:true});
 const capture=()=>captureNxAuthorizerSourcesV1(directory,row.entries[0]!,AbortSignal.timeout(60000),{installed:true});
 if("refusal"in row){await expect(capture()).rejects.toThrow(row.refusal);return;}
 const captured=await capture(),imports=nxAuthorizerCapturedImportsV1(directory,captured);
 for(const[path,expected]of Object.entries(row.admitted))expect(imports.get(path)).toEqual(expected);
}),70000);

for(const row of corpus.loader.cases)test("loader case "+row.id,()=>withDirectory(async temporary=>{
 const directory=realpathSync(temporary),install=()=>{write(directory,"node_modules/"+corpus.loader.package+"/package.json",JSON.stringify({name:corpus.loader.package,version:"1.0.0",main:"index.js"}));write(directory,"node_modules/"+corpus.loader.package+"/index.js","module.exports='early';");};
 fixture(directory,row.files);mkdirSync(join(directory,"node_modules"),{recursive:true});
 const captured=await captureNxAuthorizerSourcesV1(directory,"a.ts",AbortSignal.timeout(60000),{installed:true}),bytes=nxAuthorizerCapturedBytesV1(captured),imports=nxAuthorizerCapturedImportsV1(directory,captured);
 const contents=new ContentStoreV1(directory),text=manifestTextV1({version:1,root:directory,entry:"a.ts",files:captured.manifest.sources.map(source=>{contents.put(source.sha256,Buffer.from(bytes.get(source.path)!));return{...source,size:bytes.get(source.path)!.byteLength,imports:imports.get(source.path)!};})}),snapshot=join(directory,"snapshot.json");writeFileSync(snapshot,text);
 if(row.installedAtStart)install();
 const descriptor=openSync(snapshot,"r");
 try{
  const run=spawnSync(process.execPath,[...capturedLoaderPrefixV1(buildSourceClosureStreamLoaderV1),createHash("sha256").update(text).digest("hex")],{cwd:directory,encoding:"utf8",env:{...process.env,BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0",SEMIO_LANGUAGE:"en",SEMIO_CONTENTS_DIRECTORY:directory},stdio:["ignore","pipe","pipe",descriptor]});
  if(row.refusal!==undefined){expect(run.status).not.toBe(0);expect(run.stderr).toContain(row.refusal);return;}
  expect({status:run.status,out:run.stdout.trim(),err:run.stderr}).toEqual({status:0,out:row.out,err:""});
  rmSync(join(directory,"node_modules",corpus.loader.package),{recursive:true,force:true});
  const native=spawnSync(process.execPath,["--eval","await(await import("+JSON.stringify(join(directory,"a.ts"))+")).runCapturedBuildSourceV1();"],{cwd:directory,encoding:"utf8"});
  expect(native.stdout.trim()).toBe(row.out);
 }finally{closeSync(descriptor);}
}),90000);

test("a capture of the front door without any installed package admits what is only loaded lazily as absent",async()=>{
 const census=new Map<string,string>();
 for(const entry of corpus.frontDoor.captured)for(const source of(await censusNxAuthorizerSourcesV1(root,entry,AbortSignal.timeout(240000),{installed:true})).sources)census.set(source.path,source.path);
 await withDirectory(async directory=>{
  const manifests=nxAuthorizerWorkspaceManifestsV1(new Uint8Array(readFileSync(join(root,"package.json"))));
  cpSync(join(root,"package.json"),join(directory,"package.json"));
  for(const manifest of manifests){if(!existsSync(join(root,manifest)))continue;mkdirSync(dirname(join(directory,manifest)),{recursive:true});cpSync(join(root,manifest),join(directory,manifest));const name=JSON.parse(readFileSync(join(root,manifest),"utf8")).name as string;mkdirSync(dirname(join(directory,"node_modules",name)),{recursive:true});symlinkSync(dirname(join(directory,manifest)),join(directory,"node_modules",name));}
  for(const path of census.keys()){mkdirSync(dirname(join(directory,path)),{recursive:true});cpSync(join(root,path),join(directory,path));}
  const targets=new Set<string>();
  for(const entry of corpus.frontDoor.captured){
   const captured=await captureNxAuthorizerSourcesV1(directory,entry,AbortSignal.timeout(240000),{installed:true});
   for(const map of nxAuthorizerCapturedImportsV1(directory,captured).values())for(const target of Object.values(map))if(target.startsWith("installed:"))targets.add(target);
  }
  expect([...targets].filter(target=>!target.endsWith("@absent"))).toEqual([]);
  expect(targets.has("installed:typescript@absent")).toBe(true);
 });
},600000);
