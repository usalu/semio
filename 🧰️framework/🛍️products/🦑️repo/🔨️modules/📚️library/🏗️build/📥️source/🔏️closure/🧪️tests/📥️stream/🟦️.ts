import{capturedLoaderPrefixV1}from"../../🍞️bun/🚚️launch/🟨️.mjs";
import{fileURLToPath}from"node:url";
import{relative}from"node:path";
import * as path from "node:path";
import{physicalSourceOriginV1}from"../../../../📥️inputs/🔏️revision/🟨️.mjs";
import{captureCompilerBuildSourceClosureV1}from"../../🏗️compiler/🟦️.ts";
import{test,expect}from"bun:test";
import Ajv from"ajv";
import{Database}from"bun:sqlite";
import{createHash}from"node:crypto";
import{mkdtemp,writeFile,readFile,rm}from"node:fs/promises";
import{createRequire}from"node:module";
import{join,isAbsolute}from"node:path";
import ts from"typescript";
import{withRepositoryTestArtifactsV1,repositoryTestArtifactRootV1}from"../../../../../../🧪️test/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import schema from"../../🧬️schema/🔣️.json";
import fixture from"./🔣️.json";
import diagnosticCases from"./🧫️diagnostic.json";
import{buildSourceClosureStreamLoaderV1,buildSourceClosureIdentityV1,type BuildSourceClosureV1}from"../../🟦️.ts";
import{closureRefusalV1,closureRefusalMessagesV1}from"../../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧭️sites/🟦️.ts";
import{runOwnedCommand}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️owned-execution/🟦️.ts";
import{withBuildTestInvocationV1}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/📥️invocation/🟦️.ts";
import{createIssuedResourceControlV1,scriptInvocationEnvironment,scriptResourceProcessEnvironmentV1}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️owned-execution/📥️auxiliary/🧪️tests/🟦️.ts";
const repository=await privateRepositoryWorkspaceV1();
const digest=(value:Uint8Array|string)=>createHash("sha256").update(value).digest("hex");

test("immutable auxiliary snapshot boundaries match the independent SQLite contract",()=>{const loader=buildSourceClosureStreamLoaderV1,start=loader.indexOf("\nconst hash="),end=loader.indexOf("\nconst redirectCapturedBuiltinReadsV1="),tally={seen:0},bufferShim=Object.freeze({alloc:(size:number,fill?:string|number)=>Buffer.alloc(size,fill as never),allocUnsafe:(size:number)=>Buffer.allocUnsafe(size),from:(value:any,...rest:any[])=>(Buffer.from as (...parts:any[])=>Buffer)(value,...rest),concat:(list:readonly Uint8Array[],size?:number)=>{tally.seen=list.length;return Buffer.concat(list,size);}}),reader=new Function("fs","crypto","process","Buffer","tally",loader.slice(start,end)+";return{bytes:encoded.length,blocks:tally.seen,loaderSha256:loaderIdentity(),args};"),readerRun=(fsValue:unknown,processValue:unknown)=>{tally.seen=0;return reader(fsValue,{createHash},processValue,bufferShim,tally);},db=new Database(":memory:"),ajv=new Ajv({strict:true});expect(start).toBeGreaterThan(0);expect(end).toBeGreaterThan(start);for(const code of new Set([...loader.matchAll(/refusal\('([a-z-]+)'/gu)].map(match=>match[1]!))){const row=(closureRefusalMessagesV1 as Record<string,Record<string,{refusal:string}>>)[code];expect(row,code).toBeDefined();for(const language of["en","de"])expect(row?.[language]?.refusal,code+" "+language).toBeTruthy();}try{for(const row of fixture.cases){expect(ajv.validate(schema.definitions.StreamCase,row),row.name).toBe(true);const unit=row.name==="multibyte-utf8-snapshot"?Buffer.from("α🙂ab"):Buffer.alloc(65536,97),hasher=createHash("sha256");for(let at=0;at<row.bytes;at+=unit.length)hasher.update(unit.subarray(0,Math.min(unit.length,row.bytes-at)));const expected=row.digest==="invalid"?"invalid":row.digest==="changed"?"0".repeat(64):hasher.digest("hex"),file="/"+createHash("sha256").update(loader).digest("hex")+".loader.js",execArgv=row.eval==="duplicate"?["--eval",loader,"--eval",loader]:[],processValue={execArgv,argv:["bun",row.eval==="missing"?"/script.ts":file,expected,"α🙂",""],env:{}};let offset=0;const fsValue={readFileSync:()=>loader,fstatSync:()=>({isFile:()=>false}),readSync:(descriptor:number,buffer:Buffer,start:number,length:number)=>{expect(descriptor).toBe(3);const count=Math.min(length,row.bytes-offset,row.name==="fragmented-snapshot-transport"?1:length);for(let at=0;at<count;at++)buffer[start+at]=unit[(offset+at)%unit.length]!;offset+=count;return count;}},oracle=db.query("select ?1<=?2 and ?3='same' and ?4='single' accepted").get(row.bytes,schema.definitions.Policy.const.maximumSnapshotBytes,row.digest,row.eval)as{accepted:number};expect(Boolean(oracle.accepted),row.name).toBe(row.accepted);if(row.accepted){const result=readerRun(fsValue,processValue);expect(result).toEqual({bytes:row.bytes,blocks:Math.ceil(row.bytes/schema.definitions.Policy.const.readChunkBytes),loaderSha256:digest(loader),args:["α🙂",""]});}else expect(()=>readerRun(fsValue,processValue)).toThrow();}}finally{db.close();}});

test("actual auxiliary immutable loader binds eval bytes argv and physical Source",()=>withBuildTestInvocationV1(async original=>{
 const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!artifacts||!isAbsolute(artifacts)||join(artifacts,"al-xxxxxx","helper.ts").length>256)throw Error("Bounded issued auxiliary fixture artifacts required");const area=await mkdtemp(join(artifacts,"al-")),entry=join(area,"entry.ts"),helper=join(area,"helper.ts"),data=join(area,"data.json"),entryText='import{readFileSync,writeFileSync}from"node:fs";import{enabled}from"./helper.ts";import data from"./data.json";export async function runCapturedBuildSourceV1(args,proof){proof.recheck();const ordinary=readFileSync(0,"utf8"),selected=import.meta.semioCapturedPhysicalSources;let changed=false;if(args[0]==="mutate"){writeFileSync(import.meta.path,"changed");try{proof.recheck();}catch{changed=true;}}console.log(JSON.stringify({args,snapshot:proof.snapshot,root:proof.root,sha256:proof.sha256,loaderSha256:proof.loaderSha256,definedLoader:import.meta.semioCapturedLoaderIdentity,selected,ordinary,enabled,data,changed}));}',helperText='export const enabled=true;',dataText='{"selected":true}';let failed=false,primary:unknown;
 try{for(const mode of["valid","digest","physical","mutate"]){await writeFile(entry,entryText);await writeFile(helper,helperText);await writeFile(data,dataText);const files=[{path:"entry.ts",text:entryText,imports:{"./helper.ts":"helper.ts","./data.json":"data.json"}},{path:"helper.ts",text:helperText,imports:{}},{path:"data.json",text:dataText,imports:{}}].map(row=>({path:row.path,sha256:digest(row.text),base64:Buffer.from(row.text).toString("base64"),imports:row.imports as Record<string,string>})).sort((a,b)=>Buffer.compare(Buffer.from(a.path),Buffer.from(b.path))),snapshot:BuildSourceClosureV1={version:1,root:area,entry:"entry.ts",files},text=JSON.stringify(snapshot),sha256=buildSourceClosureIdentityV1(snapshot),control=createIssuedResourceControlV1(original,"build:auxiliary-source-fixture",15000),observed={stdout:"",stderr:""};if(mode==="physical")await writeFile(helper,"export const enabled=false;");let rejected=false;try{await runOwnedCommand(process.execPath,[...capturedLoaderPrefixV1(buildSourceClosureStreamLoaderV1),mode==="digest"?"0".repeat(64):sha256,mode,"α🙂",""],process.cwd(),"auxiliary-source-fixture",15000,{auxiliaryInput:{version:1,text},input:"caller stdin α🙂",control,signal:control.signal,env:scriptInvocationEnvironment(original,process.env),stdout:"ignore",output:{maximumBytes:8192,maximumLines:64},outputConsumer:(bytes,stream)=>{observed[stream]+=Buffer.from(bytes).toString("utf8");}});}catch{rejected=true;}if(mode==="digest"){expect(rejected,observed.stderr).toBe(true);expect(observed.stderr).toContain("snapshot-changed");continue;}expect(rejected,observed.stderr).toBe(false);const row=JSON.parse(observed.stdout);expect(row).toEqual({args:[mode,"α🙂",""],snapshot:null,root:area,sha256,loaderSha256:digest(buildSourceClosureStreamLoaderV1),definedLoader:digest(buildSourceClosureStreamLoaderV1),selected:{version:1,root:area,sources:files.map(({path,sha256})=>({path,sha256}))},ordinary:"caller stdin α🙂",enabled:true,data:{selected:true},changed:false});}}
 catch(error){failed=true;primary=error;}finally{try{await rm(area,{recursive:true,force:true});}catch(error){if(!failed){failed=true;primary=error;}}}if(failed)throw primary;
}),75000);

test("workspace CommonJS facades consume the canonical default object against SQLite",async()=>{const origin=physicalSourceOriginV1(import.meta.url,(import.meta as ImportMeta&{semioPhysicalSourceURL?:string}).semioPhysicalSourceURL),urls={bun:new URL("../../../../../🗂️workspaces/🟦️bun/🟦️.ts",origin),payload:new URL("../../../../../🗂️workspaces/📦️payload/🟦️.ts",origin)},db=new Database(":memory:"),ajv=new Ajv({strict:true});try{for(const row of fixture.commonJsCases){expect(ajv.validate(schema.definitions.CommonJsBoundaryCase,row),row.name).toBe(true);expect(ajv.validate(schema.definitions.CommonJsBoundaryCase,{...row,member:fixture.commonJsCases.find(candidate=>candidate.owner!==row.owner)!.member}),row.name).toBe(false);const oracle=db.query("select case ?1 when 'bun' then 'createBunWorkspaceOwnershipV1' when 'payload' then 'ownsPayload' end member").get(row.owner)as{member:string};expect(row.member).toBe(oracle.member);const source=ts.createSourceFile(row.owner,await readFile(urls[row.owner as keyof typeof urls],"utf8"),ts.ScriptTarget.Latest,true),imports=source.statements.filter(ts.isImportDeclaration).filter(node=>ts.isStringLiteral(node.moduleSpecifier)&&node.moduleSpecifier.text==="./🟨️.cjs");expect(imports).toHaveLength(1);const clause=imports[0]!.importClause;expect(clause?.name?.text).toBe("physicalModule");expect(clause?.namedBindings).toBeUndefined();expect(source.statements.some(node=>ts.isVariableStatement(node)&&node.declarationList.declarations.some(value=>ts.isObjectBindingPattern(value.name)&&value.initializer?.getText(source)==="physicalModule"&&value.name.elements.some(member=>(member.propertyName??member.name).getText(source)===row.member)))).toBe(true);}}finally{db.close();}},25000);

test("actual immutable child invokes both CommonJS default-object factories",()=>withBuildTestInvocationV1(async original=>withRepositoryCompilerRuntimeEntriesV1(testCheckoutRootV1(),original,createIssuedResourceControlV1(original,"test:runtime-entries",0),()=>withRepositoryTestArtifactsV1(repository.root,original,createIssuedResourceControlV1(original,"test:commonjs-artifacts",0),async()=>{
 const artifacts=repositoryTestArtifactRootV1(repository.root);if(!isAbsolute(artifacts)||join(artifacts,"cm-xxxxxx","ownership.cjs").length>256)throw Error("Bounded issued CommonJS fixture artifacts required");const area=await mkdtemp(join(artifacts,"cm-")),db=new Database(":memory:");let failed=false,primary:unknown;
 try{const files=fixture.commonJsCases.map(row=>({path:row.owner+".cjs",text:"module.exports={"+row.member+":value=>value};",imports:{}})),entryText='import ownership from"./bun.cjs";import payload from"./payload.cjs";export async function runCapturedBuildSourceV1(args,proof){proof.recheck();console.log(JSON.stringify([ownership.createBunWorkspaceOwnershipV1(args[0]),payload.ownsPayload(args[1])]));}';files.push({path:"entry.ts",text:entryText,imports:{"./bun.cjs":"bun.cjs","./payload.cjs":"payload.cjs"}});for(const row of files)await writeFile(join(area,row.path),row.text);const require=createRequire(join(area,"entry.ts")),oracle=fixture.commonJsCases.map(row=>{const result=require(join(area,row.owner+".cjs"))[row.member](row.name);expect(result).toBe((db.query("select ?1 value").get(row.name)as{value:string}).value);return result;}),snapshot:BuildSourceClosureV1={version:1,root:area,entry:"entry.ts",files:files.map(row=>({path:row.path,sha256:digest(row.text),base64:Buffer.from(row.text).toString("base64"),imports:row.imports as Record<string,string>})).sort((a,b)=>Buffer.compare(Buffer.from(a.path),Buffer.from(b.path)))},control=createIssuedResourceControlV1(original,"build:commonjs-fixture",30000),observed={stdout:"",stderr:""};await runOwnedCommand(process.execPath,[...capturedLoaderPrefixV1(buildSourceClosureStreamLoaderV1),buildSourceClosureIdentityV1(snapshot),...fixture.commonJsCases.map(row=>row.name)],process.cwd(),"commonjs-source-fixture",30000,{auxiliaryInput:{version:1,text:JSON.stringify(snapshot)},control,signal:control.signal,env:scriptInvocationEnvironment(original,process.env),stdout:"ignore",output:{maximumBytes:8192,maximumLines:64},outputConsumer:(bytes,stream)=>{observed[stream]+=Buffer.from(bytes).toString("utf8");}});expect(JSON.parse(observed.stdout),observed.stderr).toEqual(oracle);}
 catch(error){failed=true;primary=error;}finally{db.close();try{await rm(area,{recursive:true,force:true});}catch(error){if(!failed){failed=true;primary=error;}}}if(failed)throw primary;
}))),45000);

/** 🧪️ Runs genuine first-party facade values through the captured CommonJS boundary used by startup. */
test("actual captured workspace CommonJS facades preserve public value behavior",()=>withBuildTestInvocationV1(async original=>withRepositoryCompilerRuntimeEntriesV1(testCheckoutRootV1(),original,createIssuedResourceControlV1(original,"test:runtime-entries",0),()=>withRepositoryTestArtifactsV1(repository.root,original,createIssuedResourceControlV1(original,"test:real-commonjs-artifacts",0),async()=>{
 const root=process.cwd(),artifacts=repositoryTestArtifactRootV1(repository.root),origin=physicalSourceOriginV1(import.meta.url,(import.meta as ImportMeta&{semioPhysicalSourceURL?:string}).semioPhysicalSourceURL);if(!isAbsolute(artifacts)||join(artifacts,"cf-xxxxxx","entry.ts").length>256)throw Error("Bounded genuine CommonJS fixture artifacts required");const area=await mkdtemp(join(artifacts,"cf-")),entry=join(area,"entry.ts"),db=new Database(":memory:"),control=createIssuedResourceControlV1(original,"test:real-commonjs-facades",75000);let failed=false,primary:unknown;
 try{const specifier=(url:URL)=>{const local=relative(area,fileURLToPath(url)).replaceAll("\\","/");return local.startsWith(".")?local:"./"+local;},entryText='import{parseBunWorkspaceDeclaration}from'+JSON.stringify(specifier(new URL("../../../../../🗂️workspaces/🟦️bun/🟦️.ts",origin)))+';import{ownsPayload}from'+JSON.stringify(specifier(new URL("../../../../../🗂️workspaces/📦️payload/🟦️.ts",origin)))+';import{receiveScriptProcessInvocation}from'+JSON.stringify(specifier(new URL("../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts",origin)))+';import fixture from'+JSON.stringify(specifier(new URL("./🔣️.json",origin)))+';import{join}from"node:path";/** 🌱️ Receives the genuine facade fixture birth under its caller Original. */async function runScriptProgram():Promise<void>{await receiveScriptProcessInvocation(process.env,async _original=>{const root=process.cwd(),actual=fixture.commonJsFacadeCases.map(row=>({name:row.name,declaration:parseBunWorkspaceDeclaration(row.declaration),owns:ownsPayload({absDir:join(root,"owner"),name:row.ownerName,exports:{".":row.target}},{absDir:join(root,"owner","payload"),name:row.payloadName})}));console.log("actual-cjs-facades:"+JSON.stringify(actual));});}export async function runCapturedBuildSourceV1(_args:readonly string[],proof:Readonly<{recheck:()=>void}>):Promise<void>{proof.recheck();await runScriptProgram();}if(import.meta.main)await runScriptProgram();';
 const oracle=fixture.commonJsFacadeCases.map(row=>{expect(new Ajv({strict:true}).validate(schema.definitions.CommonJsFacadeCase,row),row.name).toBe(true);const projected=db.query("select json_extract(?1,'$.declaration') declaration,json_extract(?1,'$.ownerName')=json_extract(?1,'$.payloadName') and json_extract(?1,'$.target') glob './payload/*' owns").get(JSON.stringify(row))as{declaration:string;owns:number};expect(Boolean(projected.owns),row.name).toBe(row.expectedOwns);return{name:row.name,declaration:JSON.parse(projected.declaration),owns:Boolean(projected.owns)};});await writeFile(entry,entryText);const snapshot=await captureCompilerBuildSourceClosureV1(root,relative(root,entry).replaceAll("\\","/"),original,control),observed={stdout:"",stderr:""};for(const owner of["🟦️bun","📦️payload"])for(const leaf of["🟦️.ts","🟨️.cjs"])expect(snapshot.files.some(file=>file.path.endsWith("/🗂️workspaces/"+owner+"/"+leaf))).toBe(true);await runOwnedCommand(process.execPath,[...capturedLoaderPrefixV1(buildSourceClosureStreamLoaderV1),buildSourceClosureIdentityV1(snapshot)],root,"real-commonjs-facade-source-fixture",30000,{auxiliaryInput:{version:1,text:JSON.stringify(snapshot)},control,signal:control.signal,env:scriptResourceProcessEnvironmentV1(control,process.env),stdout:"ignore",output:{maximumBytes:16384,maximumLines:64},outputConsumer:(bytes,stream)=>{observed[stream]+=Buffer.from(bytes).toString("utf8");}});const records=observed.stdout.split(/\r?\n/u).filter(line=>line.startsWith("actual-cjs-facades:"));expect(records,observed.stderr).toHaveLength(1);expect(JSON.parse(records[0]!.slice("actual-cjs-facades:".length)),observed.stderr).toEqual(oracle);
 }catch(error){failed=true;primary=error;}finally{db.close();try{await rm(area,{recursive:true,force:true});}catch(error){if(!failed){failed=true;primary=error;}}}if(failed)throw primary;
}))),90000);

import{admitCapturedImagesV1,redirectCapturedBuiltinReadsV1,splitCapturedSnapshotV1}from"../../🍞️bun/🟦️.ts";
import{closeSync as closeFileV1,mkdtempSync as makeTemporaryV1,openSync as openFileV1,readFileSync as readFileSyncV1,readdirSync as listDirectoryV1,rmSync as removeTreeV1,truncateSync as truncateFileV1,writeFileSync as writeFileSyncV1}from"node:fs";
import{spawn as spawnV1}from"node:child_process";
import{tmpdir as temporaryDirectoryV1}from"node:os";
import{privateRepositoryWorkspaceV1,testCheckoutRootV1}from"../../../../../🧪️testing/🧫️private-repository/🟦️.ts";
import{withRepositoryCompilerRuntimeEntriesV1}from"../../🚪️command/🔌️runtime/🟦️.ts";

const builtinTargetsV1=new Map([["node:fs","./.semio-captured-fs"],["fs","./.semio-captured-fs"],["node:fs/promises","./.semio-captured-fs-promises"],["fs/promises","./.semio-captured-fs-promises"],["node:module","./.semio-captured-module"],["module","./.semio-captured-module"]]);
/** 🕰️ The tokenizer the loader had before the seam was made lazy, kept verbatim as the oracle of the redirect. */
const referenceRedirectV1=(source:string,commonJs=false)=>{const parser=new Bun.Transpiler({loader:'js',target:'bun'}),targets=builtinTargetsV1,expected=parser.scan(source).imports.filter(row=>targets.has(row.path)).length,changes:{start:number;end:number;value:string}[]=[];let previous='',prior='';const token=(value:string)=>{prior=previous;previous=value;};for(let at=0;at<source.length;){const char=source[at]!;if(/\s/.test(char)){at++;continue;}if(char==='/'&&source[at+1]==='/'){at=source.indexOf('\n',at+2);if(at<0)break;continue;}if(char==='/'&&source[at+1]==='*'){const end=source.indexOf('*/',at+2);if(end<0)throw Error('Closed compiler comment required');at=end+2;continue;}if(char===String.fromCharCode(96)){at++;while(at<source.length){if(source[at]==='\\'){at+=2;continue;}if(source[at++]===String.fromCharCode(96))break;}token('literal');continue;}if(char==='"'||char==="'"){const start=at++,quote=char;while(at<source.length){if(source[at]==='\\'){at+=2;continue;}if(source[at++]===quote)break;}const raw=source.slice(start,at),value=raw.slice(1,-1);if(targets.has(value)&&(previous==='from'||previous==='import'||previous==='('&&(prior==='import'||!commonJs&&['require','__require'].includes(prior))))changes.push({start,end:at,value:JSON.stringify(targets.get(value))});token('literal');continue;}if(/[A-Za-z_$]/.test(char)){const start=at++;while(/[A-Za-z0-9_$]/.test(source[at]??''))at++;token(source.slice(start,at));continue;}token(char);at++;}if(changes.length!==expected)throw Error('Closed compiler builtin-read import coverage refused');let result=source;for(const change of changes.reverse())result=result.slice(0,change.start)+change.value+result.slice(change.end);if(parser.scan(result).imports.some(row=>targets.has(row.path)))throw Error('Mutable compiler builtin read remained');return result;};
/** 🌳️ The module specifiers of a built-in read that the TypeScript syntax tree finds: static imports and re-exports, `import()` and (outside CommonJS) `require()` with a string literal. */
const syntaxTreeSpecifiersV1=(text:string,commonJs:boolean)=>{const found:string[]=[],file=ts.createSourceFile("x.js",text,ts.ScriptTarget.ESNext,true,ts.ScriptKind.JS),visit=(node:ts.Node)=>{if((ts.isImportDeclaration(node)||ts.isExportDeclaration(node))&&node.moduleSpecifier&&ts.isStringLiteral(node.moduleSpecifier))found.push(node.moduleSpecifier.text);else if(ts.isCallExpression(node)&&node.arguments.length===1&&ts.isStringLiteral(node.arguments[0]!)&&(node.expression.kind===ts.SyntaxKind.ImportKeyword||!commonJs&&ts.isIdentifier(node.expression)&&["require","__require"].includes(node.expression.text)))found.push((node.arguments[0] as ts.StringLiteral).text);ts.forEachChild(node,visit);};visit(file);return found.filter(name=>builtinTargetsV1.has(name));};
test("a transpiled ESM module that reads a built-in through require refuses the whole capture while its import form is redirected",()=>{
 const transpile=(text:string)=>new Bun.Transpiler({loader:"ts",target:"bun"}).transformSync(text),parser=new Bun.Transpiler({loader:"js",target:"bun"}),refusal=(code:string,fields:Readonly<Record<string,string>>)=>closureRefusalV1(code as never,fields,{SEMIO_LANGUAGE:"en"});
 const probe=transpile('import{existsSync}from"node:fs";export const f=()=>{require("node:fs").appendFileSync("a","b");return existsSync("a");};');
 expect(()=>redirectCapturedBuiltinReadsV1(probe,false,parser,builtinTargetsV1,refusal,"tools/probe.ts")).toThrow(/builtin-read import coverage refused.*tools\/probe\.ts.*mode=esm/u);
 const clean=transpile('import{appendFileSync,existsSync}from"node:fs";export const f=()=>{appendFileSync("a","b");return existsSync("a");};');
 expect(redirectCapturedBuiltinReadsV1(clean,false,parser,builtinTargetsV1,refusal,"tools/clean.ts")).toContain('"./.semio-captured-fs"');
});

test("coverage refusal identifies the captured owner and matched count",()=>{
 const parser={scan:()=>({imports:[{path:"node:fs"}]})};
 for(const language of ["en","de"]){
  const run=()=>redirectCapturedBuiltinReadsV1('const label="node:fs";',false,parser,builtinTargetsV1,(code,fields)=>closureRefusalV1(code,fields,{SEMIO_LANGUAGE:language}),"tools/sample.js");
  expect(run).toThrow(/tools\/sample\.js.*1.*0/u);
 }
});
const redirectCasesV1=[
 'import fs from"node:fs";import{readFileSync}from\'fs\';export*from"fs/promises";import"node:module";const a=await import("node:fs");const r=require("fs");const q=require ( \'module\' );',
 '// import x from "fs"\n/* import y from \'node:fs\' */import z from "fs";\nconst text=`import x from "fs"`;const s="import q from \'fs\'";x.from("fs");',
 'import { a as b } from "node:fs/promises";\nexport { b } from "fs";\nconst t = { from: "fs", import: "module" };',
 'const re=/import x from "fs"/;const d=import\n("node:module");',
 'import fsx from"./notfs.ts";import m from"module-x";const p=require("fs-extra");',
 "import x from 'f\\u0073';",
 'export default function f(){return "fs"}',
];
test("the built-in read redirect gives the tokenizer's result on every library file, finds what the TypeScript syntax tree finds, and refuses what it cannot count",()=>{
 const parser=new Bun.Transpiler({loader:"js",target:"bun"}),base=fileURLToPath(new URL("../../../../",import.meta.url)),files:string[]=[];
 const walk=(directory:string)=>{for(const entry of listDirectoryV1(directory,{withFileTypes:true})){if(entry.name==="node_modules"||entry.name===".cache")continue;const path=join(directory,entry.name);if(entry.isDirectory())walk(path);else if(/\.(?:ts|mjs|js|cjs)$/u.test(entry.name))files.push(path);}};
 walk(base);
 const texts=files.map(path=>new Bun.Transpiler({loader:/\.ts$/u.test(path)?"ts":"js",target:"bun"}).transformSync(readFileSyncV1(path,"utf8"))).concat(redirectCasesV1.map(source=>{try{return new Bun.Transpiler({loader:"js",target:"bun"}).transformSync(source);}catch{return source;}}));
 expect(texts.length).toBeGreaterThan(600);let changed=0,agreed=0,onlyNew=0;
 for(const text of texts)for(const commonJs of[false,true]){
  let old:string|undefined,now:string|undefined;try{old=referenceRedirectV1(text,commonJs);}catch{}try{now=redirectCapturedBuiltinReadsV1(text,commonJs,parser,builtinTargetsV1,closureRefusalV1);}catch{}
  if(old!==undefined){expect(now).toBe(old);agreed++;}
  if(now!==undefined){
   if(old===undefined)onlyNew++;
   expect(parser.scan(now).imports.some(row=>builtinTargetsV1.has(row.path))).toBe(false);
   const marker=/"\.\/\.semio-captured-(?:fs|fs-promises|module)"/gu,written=(now.match(marker)??[]).length-(text.match(marker)??[]).length;
   if(now!==text)changed++;
   expect(written,"the changed literals are the specifiers the syntax tree finds").toBe(syntaxTreeSpecifiersV1(text,commonJs).length);
  }
 }
 expect(changed).toBeGreaterThan(100);expect(agreed).toBeGreaterThan(300);expect(onlyNew).toBeLessThan(40);
 expect(()=>redirectCapturedBuiltinReadsV1('/* never closed\nimport x from "fs"',false,parser,builtinTargetsV1,closureRefusalV1)).toThrow();
 expect(redirectCapturedBuiltinReadsV1('const answer=42;',false,parser,builtinTargetsV1,closureRefusalV1)).toBe('const answer=42;');
});


test("builtin count refusal preserves its original cause and names the bounded captured module",()=>{
 for(const row of diagnosticCases){
  expect(syntaxTreeSpecifiersV1(row.source,row.commonJs)).toHaveLength(1);
  const parser={scan:()=>({imports:[{path:"fs"},{path:"fs"}]})},original=Object.assign(new Error("original refusal"),{code:"original-code"});
  let received:unknown;try{redirectCapturedBuiltinReadsV1(row.source,row.commonJs,parser,builtinTargetsV1,()=>original,row.module);}catch(error){received=error;}
  expect(received).toBe(original);expect(original.code).toBe("original-code");
  expect(original.message).toBe("original refusal [module="+JSON.stringify(row.module)+" mode="+row.mode+"]");
 }
});


test("the captured loader supplies a relative module to both source modes",()=>{
 const loader=buildSourceClosureStreamLoaderV1,start=loader.indexOf("const redirectParser="),end=loader.indexOf("const orderedSourceFiles=",start);
 expect(start).toBeGreaterThan(0);expect(end).toBeGreaterThan(start);
 const Parser=class{scan(){return{imports:[{path:"fs"},{path:"fs"}]}}},original=Object.assign(new Error("original refusal"),{code:"original-code"}),wrapper=new Function("Bun","redirectCapturedBuiltinReadsV1","refusal","path","value","resolutions",loader.slice(start,end)+";return redirect")({Transpiler:Parser},redirectCapturedBuiltinReadsV1,()=>original,path,{root:path.join("root","workspace")},new Map());
 for(const row of diagnosticCases){original.message="original refusal";expect(()=>wrapper(row.source,path.join("root","workspace",row.module),row.commonJs)).toThrow("original refusal [module="+JSON.stringify(row.module)+" mode="+row.mode+"]");}
 expect(loader).toContain("redirect(transformed,name)");expect(loader).toContain("),name,true)");
 const long="x".repeat(300);original.message="original refusal";expect(()=>wrapper('import x from "fs";',path.join("root","workspace",long),false)).toThrow("module="+JSON.stringify(long.slice(0,256))+" mode=esm");
});

const snapshotRowsV1=()=>{
 const rows=[["entry.ts","export const a=1;",{"./h.ts":"h.ts","base64":"installed:base64@1.0.0","path":"h.ts"}],["h.ts","export const h=\"α🙂\";",{}],["🧪️dir/emoji🙂.ts","export const e=2;",{}],['we"ird,base64.ts',"export const w=3;",{}],["empty.txt","",{}],["bytes.bin",Buffer.from(Array.from({length:256},(_,at)=>at)),{}]] as const;
 return rows.map(([path,body,imports])=>{const bytes=typeof body==="string"?Buffer.from(body):body;return{path,sha256:createHash("sha256").update(bytes).digest("hex"),base64:bytes.toString("base64"),imports:imports as Record<string,string>};});
};
const limitsV1=schema.definitions.Policy.const,joinerV1={join:(...parts:string[])=>parts.join("/").replace(/\/+/gu,"/"),isAbsolute:(value:string)=>value.startsWith("/")};
const admitV1=(files:{path:string;sha256:string;base64:string;imports:Record<string,string>}[],lazy:boolean,raw?:string)=>{
 const text=raw??JSON.stringify({version:1,root:"/r",entry:"entry.ts",files}),encoded=Buffer.from(text),split=lazy?splitCapturedSnapshotV1(encoded):undefined,value=JSON.parse(split?split.text:text);
 return{split,table:admitCapturedImagesV1(value,encoded,split?.spans,limitsV1,bytes=>createHash("sha256").update(bytes).digest("hex"),joinerV1,()=>{},closureRefusalV1),value,text};
};
test("a canonical snapshot is split without decoding a payload, its lazy table equals the eager one and the decoded files equal what the independent engines decode, and a bad payload is refused when it is first asked for",()=>{
 const files=snapshotRowsV1(),eager=admitV1(files,false),lazy=admitV1(files,true),db=new Database(":memory:");
 try{
  expect(lazy.split).toBeDefined();expect(lazy.split!.spans.length).toBe(files.length);
  expect((db.query("select count(*) n from json_each(?1,'$.files')").get(lazy.text)as{n:number}).n).toBe(files.length);
  for(const[index,row]of files.entries()){const[start,end]=lazy.split!.spans[index]!;expect(Buffer.from(lazy.text).toString("latin1",start,end)).toBe(row.base64);expect((db.query("select json_extract(?1,'$.files['||?2||'].sha256') h").get(lazy.text,index)as{h:string}).h).toBe(row.sha256);}
  expect(lazy.value.files.every((row:{base64:string})=>row.base64==="")).toBe(true);
  expect([...lazy.table.images.keys()]).toEqual([...eager.table.images.keys()]);expect([...lazy.table.images]).toEqual([]);
  for(const name of eager.table.images.keys()){expect(lazy.table.images.has(name)).toBe(true);const bytes=lazy.table.images.get(name)!;expect(Buffer.compare(bytes,eager.table.images.get(name)!)).toBe(0);expect(lazy.table.images.get(name)).toBe(bytes);}
  expect([...lazy.table.images].length).toBe(files.length);expect(lazy.table.images.has("/r/missing.ts")).toBe(false);expect(lazy.table.images.get("/r/missing.ts")).toBeUndefined();
  expect([...lazy.table.resolutions.entries()]).toEqual([...eager.table.resolutions.entries()]);
  const bad=snapshotRowsV1();bad[1]!.sha256="0".repeat(64);
  expect(()=>admitV1(bad,false)).toThrow("Immutable implementation image changed");
  const late=admitV1(bad,true);expect(late.table.images.get("/r/entry.ts")).toBeDefined();expect(()=>late.table.images.get("/r/h.ts")).toThrow("Immutable implementation image changed");
  const crooked=snapshotRowsV1();crooked[0]!.base64+="=";expect(()=>admitV1(crooked,true)).toThrow();expect(()=>admitV1(crooked,false)).toThrow();
  const twice=snapshotRowsV1();twice.push({...twice[0]!});expect(()=>admitV1(twice,true)).toThrow("Immutable implementation image changed");expect(()=>admitV1(twice,false)).toThrow("Immutable implementation image changed");
  const reordered=JSON.stringify({version:1,root:"/r",entry:"entry.ts",files:files.map(row=>({sha256:row.sha256,path:row.path,imports:row.imports,base64:row.base64}))});
  expect(splitCapturedSnapshotV1(Buffer.from(reordered))).toBeUndefined();
  const odd=admitV1(files,true,reordered);expect(odd.split).toBeUndefined();expect([...odd.table.images.keys()]).toEqual([...eager.table.images.keys()]);
  expect(splitCapturedSnapshotV1(Buffer.from("{}"))).toBeUndefined();
 }finally{db.close();}
});

test("the aux loader reads the snapshot from a pipe or from an inherited file descriptor with the same result, and refuses a file that is not the digest it was told",async()=>{
 const area=makeTemporaryV1(join(temporaryDirectoryV1(),"lazy-")),files=[{path:"entry.ts",body:'import{h}from"./h.ts";export async function runCapturedBuildSourceV1(args,proof){console.log(JSON.stringify({args,h,sha:proof.sha256.length}));}'},{path:"h.ts",body:'export const h="α🙂";'}].map((row):BuildSourceClosureV1["files"][number]=>({path:row.path,sha256:createHash("sha256").update(row.body).digest("hex"),base64:Buffer.from(row.body).toString("base64"),imports:row.path==="entry.ts"?{"./h.ts":"h.ts"}:{}})),snapshot:BuildSourceClosureV1={version:1,root:area,entry:"entry.ts",files},text=JSON.stringify(snapshot),digest=buildSourceClosureIdentityV1(snapshot);
 const run=(content:Buffer,transport:"pipe"|"file",expected=digest)=>new Promise<{status:number|null;out:string;err:string}>(accept=>{
  const path=join(area,"snapshot-"+Math.random().toString(16).slice(2)+".json"),descriptor=transport==="file"?(writeFileSyncV1(path,content),openFileV1(path,"r")):"pipe",child=spawnV1(process.execPath,[...capturedLoaderPrefixV1(buildSourceClosureStreamLoaderV1),expected,"x","y"],{stdio:["ignore","pipe","pipe",descriptor,"pipe"],env:{...process.env,BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0"}});
  let out="",err="";child.stdout!.on("data",data=>out+=data);child.stderr!.on("data",data=>err+=data);
  if(typeof descriptor==="number")closeFileV1(descriptor);else{child.stdio[3]!.on("error",()=>{});(child.stdio[3] as NodeJS.WritableStream).end(content);}
  child.on("close",status=>accept({status,out,err}));
 });
 try{
  const viaFile=await run(Buffer.from(text),"file"),viaPipe=await run(Buffer.from(text),"pipe");
  for(const result of[viaFile,viaPipe]){expect(result.err).toBe("");expect(result.status).toBe(0);expect(JSON.parse(result.out)).toEqual({args:["x","y"],h:"α🙂",sha:64});}
  const longer=await run(Buffer.from(text+" "),"file");expect(longer.status).not.toBe(0);expect(longer.err).toContain("snapshot");
  expect((await run(Buffer.from(text.slice(0,-2)),"file")).status).not.toBe(0);
  const wrong=await run(Buffer.from(text),"file","0".repeat(64));expect(wrong.status).not.toBe(0);expect(wrong.err).toContain("snapshot-changed: {}");
  const huge=join(area,"huge.json");writeFileSyncV1(huge,"");truncateFileV1(huge,schema.definitions.Policy.const.maximumSnapshotBytes+1);
  const refused=await run(readFileSyncV1(huge),"file");expect(refused.status).not.toBe(0);expect(refused.err).toContain("snapshot-bounded: {}");
 }finally{removeTreeV1(area,{recursive:true,force:true});}
},90000);

test("the laws of the lazy table and of the redirect have teeth: a table that skips the payload hash accepts a bad payload, a redirect that skips the count rewrites text inside a string",()=>{
 const skipHash=(0,eval)("("+admitCapturedImagesV1.toString().replace(/hash\(bytes\)\s*!==\s*row\.sha256/gu,"false")+")") as typeof admitCapturedImagesV1,bad=snapshotRowsV1();bad[1]!.sha256="0".repeat(64);
 const encoded=Buffer.from(JSON.stringify({version:1,root:"/r",entry:"entry.ts",files:bad})),split=splitCapturedSnapshotV1(encoded)!,table=skipHash(JSON.parse(split.text),encoded,split.spans,limitsV1,bytes=>createHash("sha256").update(bytes).digest("hex"),joinerV1,()=>{},closureRefusalV1);
 expect(()=>table.images.get("/r/h.ts")).not.toThrow();
 const skipCount=(0,eval)("("+redirectCapturedBuiltinReadsV1.toString().replace(/count\s*===\s*expected\s*&&/u,"")+")") as typeof redirectCapturedBuiltinReadsV1,parser=new Bun.Transpiler({loader:"js",target:"bun"}),text='import a from"fs";const s=\'x from "fs"\';';
 expect(redirectCapturedBuiltinReadsV1(text,false,parser,builtinTargetsV1,closureRefusalV1)).toBe('import a from"./.semio-captured-fs";const s=\'x from "fs"\';');
 expect(skipCount(text,false,parser,builtinTargetsV1,closureRefusalV1)).not.toBe(redirectCapturedBuiltinReadsV1(text,false,parser,builtinTargetsV1,closureRefusalV1));
});
