/** 🔎️ The compiler half of `undeclared-names.py`: reads a JSON job on standard input and writes a JSON answer to standard output. Nothing is written to disk. */
import {execFileSync} from "node:child_process";
import {existsSync,readFileSync,readdirSync,statSync} from "node:fs";
import {dirname,join,relative,resolve} from "node:path";

type Job=Readonly<{live:string;tree:string;files:readonly string[];deletes:readonly string[];beneath:Readonly<Record<string,string>>}>;
type Finding=Readonly<{path:string;line:number;column:number;code:string;name:string;text:string}>;

const job=JSON.parse(await Bun.stdin.text()) as Job;
const ts=require(join(job.live,"node_modules","typescript","lib","typescript.js")) as typeof import("typescript");
const CODES=new Set([2304,2503,2552,2580,2581,2582,2583,2584,2662,2663,18004]);
const findings:Finding[]=[],unsure:string[]=[],notes:string[]=[];
const deleted=new Set(job.deletes.map(path=>resolve(job.live,path)));

const staged=(path:string):string|undefined=>{const inside=relative(job.live,path),there=join(job.tree,inside);return !inside.startsWith("..")&&existsSync(there)&&statSync(there).isFile()?there:undefined;};
const at=(path:string):string|undefined=>staged(path)??job.beneath[relative(job.live,path)]??(deleted.has(path)||!existsSync(path)||!statSync(path).isFile()?undefined:path);
const text=(path:string):string|undefined=>{const found=at(path);return found===undefined?undefined:readFileSync(found,"utf8");};
const parsed=new Map<string,import("typescript").SourceFile>();
const parse=(path:string):import("typescript").SourceFile|undefined=>{
 let source=parsed.get(path);
 if(source===undefined){const body=text(path);if(body===undefined)return undefined;source=ts.createSourceFile(path,body,ts.ScriptTarget.ESNext,true,/\.tsx$/u.test(path)?ts.ScriptKind.TSX:/\.[cm]?js$/u.test(path)?ts.ScriptKind.JS:/\.jsx$/u.test(path)?ts.ScriptKind.JSX:ts.ScriptKind.TS);parsed.set(path,source);}
 return source;
};
const target=(from:string,specifier:string):string|undefined=>{
 const base=resolve(dirname(from),specifier),declared=base.replace(/\.([cm]?)js$/u,".d.$1ts");
 return [...declared===base?[]:[declared],base,...[".ts",".tsx",".d.ts",".mts",".js",".mjs","/index.ts","/index.tsx","/index.js"].map(end=>base+end),...[[/\.js$/u,".ts"],[/\.js$/u,".tsx"],[/\.mjs$/u,".mts"]].map(([end,with_])=>base.replace(end as RegExp,with_ as string))].find(path=>at(path)!==undefined);
};

/** 📦️ The names a module exports, `undefined` when its text does not say them all for certain. */
const exportsOf=(path:string,seen:Set<string>):Set<string>|undefined=>{
 if(seen.has(path))return new Set();
 seen.add(path);
 if(!/\.(?:[cm]?[jt]s|[jt]sx)$/u.test(path))return undefined;
 const source=parse(path);
 if(source===undefined||(source as unknown as {parseDiagnostics:readonly unknown[]}).parseDiagnostics.length>0)return undefined;
 if(/\.[cm]?jsx?$/u.test(path)&&/\bmodule\.exports\b|\bexports[.[]/u.test(source.text))return undefined;
 const names=new Set<string>();
 if(/\.[cm]?jsx?$/u.test(path))for(const [comment] of source.text.matchAll(/\/\*\*[\s\S]*?\*\//gu))if(/@(?:typedef|callback)\b/u.test(comment))for(const [word] of comment.matchAll(/[A-Za-z_$][\w$]*/gu))names.add(word);
 const bound=(name:import("typescript").BindingName):void=>{if(ts.isIdentifier(name))names.add(name.text);else for(const element of name.elements)if(!ts.isOmittedExpression(element))bound(element.name);};
 let module=false;
 for(const statement of source.statements){
  if(ts.isImportDeclaration(statement)){module=true;continue;}
  if(ts.isExportAssignment(statement)){if(statement.isExportEquals)return undefined;module=true;names.add("default");continue;}
  if(ts.isExportDeclaration(statement)){
   module=true;
   const clause=statement.exportClause;
   if(clause!==undefined){if(ts.isNamedExports(clause))for(const element of clause.elements)names.add(element.name.text);else names.add(clause.name.text);continue;}
   const specifier=(statement.moduleSpecifier as import("typescript").StringLiteral).text;
   if(!specifier.startsWith("."))return undefined;
   const next=target(path,specifier),more=next===undefined?undefined:exportsOf(next,seen);
   if(more===undefined)return undefined;
   for(const name of more)if(name!=="default")names.add(name);
   continue;
  }
  const modifiers=ts.canHaveModifiers(statement)?ts.getModifiers(statement):undefined;
  if(!modifiers?.some(item=>item.kind===ts.SyntaxKind.ExportKeyword))continue;
  module=true;
  if(modifiers.some(item=>item.kind===ts.SyntaxKind.DefaultKeyword)){names.add("default");continue;}
  if(ts.isVariableStatement(statement))for(const declaration of statement.declarationList.declarations)bound(declaration.name);
  else{const name=(statement as unknown as {name?:import("typescript").Node}).name;if(name===undefined||!ts.isIdentifier(name))return undefined;names.add(name.text);}
 }
 return module?names:undefined;
};

const near=(name:string,names:ReadonlySet<string>):string|undefined=>[...names].find(other=>other.toLowerCase()===name.toLowerCase()||Math.abs(other.length-name.length)<=1&&[...name].filter((letter,index)=>other[index]!==letter).length<=1);
const imports=(path:string,source:import("typescript").SourceFile):void=>{
 for(const statement of source.statements){
  if(!ts.isImportDeclaration(statement)&&!ts.isExportDeclaration(statement))continue;
  const specifier=statement.moduleSpecifier;
  if(specifier===undefined||!ts.isStringLiteral(specifier)||!specifier.text.startsWith("."))continue;
  const bindings=ts.isImportDeclaration(statement)?statement.importClause?.namedBindings:statement.exportClause;
  const wanted=bindings!==undefined&&(ts.isNamedImports(bindings)||ts.isNamedExports(bindings))?bindings.elements.map(element=>element.propertyName??element.name):[];
  const file=target(path,specifier.text);
  if(file===undefined){unsure.push(`${relative(job.live,path)}: no file for the import "${specifier.text}" in the stage or live`);continue;}
  if(wanted.length===0||file.endsWith(".json"))continue;
  const names=exportsOf(file,new Set());
  if(names===undefined){unsure.push(`${relative(job.live,path)}: the exports of "${specifier.text}" cannot be listed for certain`);continue;}
  for(const item of wanted){
   const name=item.text;
   if(names.has(name))continue;
   const place=source.getLineAndCharacterOfPosition(item.getStart(source)),like=near(name,names);
   findings.push({path:relative(job.live,path),line:place.line+1,column:place.character+1,code:like===undefined?"TS2305":"TS2724",name,text:`"${specifier.text}" has no exported member '${name}'${like===undefined?"":`, it has '${like}'`}`});
  }
 }
};

const roots=job.files.map(path=>resolve(job.live,path));
const options:import("typescript").CompilerOptions={target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,lib:["lib.dom.d.ts","lib.dom.asynciterable.d.ts","lib.dom.iterable.d.ts","lib.esnext.d.ts"],jsx:ts.JsxEmit.ReactJSX,strict:true,noEmit:true,skipLibCheck:true,allowImportingTsExtensions:true,isolatedModules:true,typeRoots:[join(job.live,"node_modules","@types")],types:["node","bun","react","react-dom"].filter(name=>existsSync(join(job.live,"node_modules","@types",name)))};
const host=ts.createCompilerHost(options,true);
host.getCurrentDirectory=()=>job.live;
host.fileExists=path=>at(resolve(path))!==undefined;
host.readFile=path=>text(resolve(path));
host.getSourceFile=(path,version)=>{const body=text(resolve(path));return body===undefined?undefined:ts.createSourceFile(path,body,version,true);};
host.writeFile=()=>{};
host.resolveModuleNameLiterals=literals=>literals.map(()=>({resolvedModule:undefined}));
const program=ts.createProgram(roots,options,host);
for(const item of [...program.getOptionsDiagnostics(),...program.getGlobalDiagnostics()])unsure.push(`the compiler: ${ts.flattenDiagnosticMessageText(item.messageText," ")}`);
if((program.getSourceFiles().every(file=>!file.fileName.includes("node_modules/@types/node/"))))unsure.push("the ambient types of node were not found in node_modules/@types");

const candidates:Finding[]=[];
for(const path of roots){
 const source=program.getSourceFile(path);
 if(source===undefined){unsure.push(`${relative(job.live,path)}: not read`);continue;}
 const broken=program.getSyntacticDiagnostics(source);
 if(broken.length>0){unsure.push(`${relative(job.live,path)}:${source.getLineAndCharacterOfPosition(broken[0]!.start??0).line+1}: does not parse: ${ts.flattenDiagnosticMessageText(broken[0]!.messageText," ")}`);continue;}
 if(/^\s*\/\/\s*@ts-nocheck/mu.test(source.text)){unsure.push(`${relative(job.live,path)}: switched off by @ts-nocheck`);continue;}
 imports(path,source);
 for(const item of program.getSemanticDiagnostics(source)){
  if(!CODES.has(item.code)||item.start===undefined)continue;
  const place=source.getLineAndCharacterOfPosition(item.start),message=ts.flattenDiagnosticMessageText(item.messageText," ");
  candidates.push({path:relative(job.live,path),line:place.line+1,column:place.character+1,code:`TS${item.code}`,name:source.text.slice(item.start,item.start+(item.length??0)),text:message});
 }
}

/** 🌐️ The names that other files declare for everyone: tracked declaration files without imports or exports, `declare global` blocks of those and of everything the accused files import by relative path, and the globals of packages under @types. Only files whose text can hold one are parsed. Looked up only when there is something to accuse. */
const declaredElsewhere=(from:readonly string[]):Set<string>=>{
 const names=new Set<string>(),seen=new Set<string>(),queue=[...from];
 const take=(statements:Iterable<import("typescript").Statement>):void=>{for(const statement of statements){if(ts.isVariableStatement(statement)){for(const declaration of statement.declarationList.declarations)if(ts.isIdentifier(declaration.name))names.add(declaration.name.text);}else{const name=(statement as unknown as {name?:{text?:string}}).name?.text;if(name!==undefined)names.add(name);}}};
 const augmented=(path:string):void=>{for(const statement of parse(path)?.statements??[])if(ts.isModuleDeclaration(statement)&&(statement.flags&ts.NodeFlags.GlobalAugmentation)!==0&&statement.body!==undefined&&ts.isModuleBlock(statement.body))take(statement.body.statements);};
 try{for(const tracked of execFileSync("git",["ls-files","-z","--","*.d.ts"],{cwd:job.live,encoding:"utf8",env:{...process.env,GIT_OPTIONAL_LOCKS:"0"}}).split("\0")){
  if(tracked==="")continue;
  const path=resolve(job.live,tracked),source=parse(path);
  if(source!==undefined&&!ts.isExternalModule(source))take(source.statements);else augmented(path);
 }}catch{notes.push("the tracked declaration files could not be listed");}
 try{for(const name of readdirSync(join(job.live,"node_modules","@types"))){const found=/^export as namespace ([\w$]+)/mu.exec(text(join(job.live,"node_modules","@types",name,"index.d.ts"))??"");if(found!==null)names.add(found[1]!);}}catch{}
 while(queue.length>0){
  const path=queue.pop()!;
  if(seen.has(path))continue;
  seen.add(path);
  const body=text(path);
  if(body===undefined)continue;
  if(body.includes("declare global"))augmented(path);
  for(const [,specifier] of body.matchAll(/(?:\bfrom|\bimport)\s*\(?\s*["'](\.[^"'\n]*)["']/gu)){const next=target(path,specifier!);if(next!==undefined&&/\.[cm]?tsx?$/u.test(next))queue.push(next);}
 }
 return names;
};

if(candidates.length>0){
 const known=declaredElsewhere([...new Set(candidates.map(item=>resolve(job.live,item.path)))]);
 for(const item of candidates)if(known.has(item.name))notes.push(`${item.path}:${item.line}: '${item.name}' is declared for everyone by another file`);else findings.push(item);
}
process.stdout.write(JSON.stringify({findings,unsure,notes,typescript:ts.version}));
