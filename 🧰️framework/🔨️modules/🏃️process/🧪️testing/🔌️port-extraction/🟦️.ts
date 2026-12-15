import {readFileSync} from "node:fs";
import {dirname} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import {createRequire} from "node:module";
import * as ts from "typescript";
import {refusePortExtractionV1} from "./📖️texts/🟦️.ts";

/** 🔌️ One import of the extracted module that the function needs: the local name, where it comes from and which member it names (`default`, `*` for a namespace, else the exported name). */
export interface PortImportV1{readonly local:string;readonly specifier:string;readonly imported:string;readonly attributes:Readonly<Record<string,string>>}

/** 🧭️ Where every free identifier of an extracted function comes from: its direct free identifiers, the imports, the top-level declarations copied along, the globals and the supplied ports it uses. */
export interface PortPlanV1{readonly free:readonly string[];readonly imports:readonly PortImportV1[];readonly declarations:readonly string[];readonly globals:readonly string[];readonly overridden:readonly string[]}

/** 🧰️ The independent compilers that turn the extracted TypeScript into the JavaScript that runs; a test that states a compiler-agreement law runs one extraction per entry. */
export const PORT_COMPILERS_V1=["typescript","bun"] as const;

/** 🧰️ A transpiler the test brings itself, for example a third-party compiler it already depends on; it receives the assembled TypeScript and returns JavaScript. */
export type PortTranspilerV1=(code:string)=>string|Promise<string>;

/** 🧰️ One entry of {@link PORT_COMPILERS_V1}. */
export type PortCompilerV1=(typeof PORT_COMPILERS_V1)[number];

/** 🏛️ Type argument of the extractors when the extracted top-level declaration is a class. */
export type PortConstructorV1=new(...args:any[])=>any;

/** 🔌️ A request to extract one top-level function (or arrow constant) of a product module; `ports` overrides only the identifiers the test deliberately fakes. `shared` is a fake bag several tests reuse: only the identifiers the function uses are bound and the rest are ignored, unlike `ports`, which must all be used. `source` replaces the text read from `module` (a patched or generated body) while `module` still anchors import resolution. `compiler` selects the transpiler (TypeScript by default). */
export interface PortExtractionV1{readonly module:string|{readonly href:string};readonly name:string;readonly ports?:Readonly<Record<string,unknown>>;readonly shared?:Readonly<Record<string,unknown>>;readonly source?:string;readonly compiler?:PortCompilerV1|PortTranspilerV1}

/** 🔌️ A request to extract several top-level functions of one product module into one shared scope, so they see the same module-level state; the result maps every name to its function. */
export interface PortsExtractionV1 extends Omit<PortExtractionV1,"name">{readonly names:readonly string[]}

/** 📄️ The module source and its label for a pure plan; `name` or `names` selects the extracted functions, `ports` lists the names to override and `shared` the names of a reusable bag. */
export interface PortSourceV1{readonly source:string;readonly name?:string;readonly names?:readonly string[];readonly label?:string;readonly ports?:readonly string[];readonly shared?:readonly string[]}

interface Analysis{readonly plan:PortPlanV1;readonly sourceFile:ts.SourceFile;readonly included:readonly ts.Statement[];readonly imports:readonly PortImportV1[];readonly meta:boolean;readonly label:string;readonly names:readonly string[]}

const META_PARAMETER="__portImportMeta";
const FREE_BUILTINS=new Set(["arguments"]);

const bindingNames=(name:ts.BindingName,out:Set<string>):void=>{
 if(ts.isIdentifier(name)){out.add(name.text);return;}
 for(const element of name.elements)if(ts.isBindingElement(element))bindingNames(element.name,out);
};

const hasDeclare=(node:ts.Node):boolean=>ts.canHaveModifiers(node)&&(ts.getModifiers(node)?.some(row=>row.kind===ts.SyntaxKind.DeclareKeyword)??false);

const varNames=(node:ts.Node,out:Set<string>):void=>{
 ts.forEachChild(node,child=>{
  if(ts.isFunctionLike(child)||ts.isClassLike(child))return;
  if(ts.isVariableDeclarationList(child)&&!(child.flags&ts.NodeFlags.BlockScoped))for(const row of child.declarations)bindingNames(row.name,out);
  varNames(child,out);
 });
};

const lexicalNames=(statements:readonly ts.Statement[]):Set<string>=>{
 const out=new Set<string>();
 for(const row of statements){
  if((ts.isFunctionDeclaration(row)||ts.isClassDeclaration(row)||ts.isEnumDeclaration(row))&&row.name)out.add(row.name.text);
  else if(ts.isModuleDeclaration(row)&&ts.isIdentifier(row.name))out.add(row.name.text);
  else if(ts.isImportEqualsDeclaration(row))out.add(row.name.text);
  else if(ts.isVariableStatement(row)&&row.declarationList.flags&ts.NodeFlags.BlockScoped)for(const item of row.declarationList.declarations)bindingNames(item.name,out);
 }
 return out;
};

/** 🔍️ The identifiers a declaration reads but does not bind itself, and whether it reads `import.meta`; types, labels, property names and `declare` statements are not references. @see https://tc39.es/ecma262/#sec-static-semantics-boundnames */
function freeOf(root:ts.Node):{readonly free:ReadonlySet<string>;readonly meta:boolean}{
 const free=new Set<string>(),scopes:Set<string>[]=[];let meta=false;
 const scoped=(names:Set<string>,body:()=>void):void=>{scopes.push(names);body();scopes.pop();};
 const visitName=(name:ts.PropertyName|undefined):void=>{if(name&&ts.isComputedPropertyName(name))visit(name.expression);};
 const visitBinding=(name:ts.BindingName):void=>{
  if(ts.isIdentifier(name))return;
  for(const element of name.elements)if(ts.isBindingElement(element)){visitName(element.propertyName);visitBinding(element.name);visit(element.initializer);}
 };
 const decorators=(node:ts.Node):void=>{if(ts.canHaveDecorators(node))for(const row of ts.getDecorators(node)??[])visit(row.expression);};
 const visitFunction=(node:ts.FunctionLikeDeclaration):void=>{
  decorators(node);
  if(ts.isMethodDeclaration(node)||ts.isGetAccessorDeclaration(node)||ts.isSetAccessorDeclaration(node))visitName(node.name);
  const names=new Set<string>();
  if(ts.isFunctionExpression(node)&&node.name)names.add(node.name.text);
  for(const row of node.parameters)bindingNames(row.name,names);
  if(node.body&&ts.isBlock(node.body))varNames(node.body,names);
  scoped(names,()=>{for(const row of node.parameters){decorators(row);visitBinding(row.name);visit(row.initializer);}visit(node.body);});
 };
 const visitClass=(node:ts.ClassLikeDeclaration):void=>{
  decorators(node);
  scoped(new Set(node.name?[node.name.text]:[]),()=>{
   for(const clause of node.heritageClauses??[])if(clause.token===ts.SyntaxKind.ExtendsKeyword)for(const row of clause.types)visit(row.expression);
   for(const member of node.members){
    if(ts.isPropertyDeclaration(member)){decorators(member);visitName(member.name);visit(member.initializer);}
    else if(ts.isClassStaticBlockDeclaration(member))visit(member.body);
    else if(ts.isMethodDeclaration(member)||ts.isConstructorDeclaration(member)||ts.isGetAccessorDeclaration(member)||ts.isSetAccessorDeclaration(member))visitFunction(member);
   }
  });
 };
 const loopScope=(initializer:ts.ForInitializer|undefined,node:ts.Node):void=>{
  const names=new Set<string>();
  if(initializer&&ts.isVariableDeclarationList(initializer)&&initializer.flags&ts.NodeFlags.BlockScoped)for(const row of initializer.declarations)bindingNames(row.name,names);
  scoped(names,()=>ts.forEachChild(node,visit));
 };
 function visit(node:ts.Node|undefined):void{
  if(!node)return;
  if(ts.isIdentifier(node)){if(!FREE_BUILTINS.has(node.text)&&!scopes.some(row=>row.has(node.text)))free.add(node.text);return;}
  if(ts.isTypeNode(node)||ts.isTypeAliasDeclaration(node)||ts.isInterfaceDeclaration(node)||ts.isTypeParameterDeclaration(node)||hasDeclare(node))return;
  if(ts.isMetaProperty(node)){if(node.keywordToken===ts.SyntaxKind.ImportKeyword)meta=true;return;}
  if(ts.isPropertyAccessExpression(node)){visit(node.expression);return;}
  if(ts.isShorthandPropertyAssignment(node)){visit(node.name);visit(node.objectAssignmentInitializer);return;}
  if(ts.isPropertyAssignment(node)){visitName(node.name);visit(node.initializer);return;}
  if(ts.isBreakOrContinueStatement(node))return;
  if(ts.isLabeledStatement(node)){visit(node.statement);return;}
  if(ts.isEnumMember(node)){visit(node.initializer);return;}
  if(ts.isFunctionDeclaration(node)||ts.isFunctionExpression(node)||ts.isArrowFunction(node)||ts.isMethodDeclaration(node)||ts.isConstructorDeclaration(node)||ts.isGetAccessorDeclaration(node)||ts.isSetAccessorDeclaration(node)){visitFunction(node);return;}
  if(ts.isClassDeclaration(node)||ts.isClassExpression(node)){visitClass(node);return;}
  if(ts.isBlock(node)||ts.isModuleBlock(node)){scoped(lexicalNames(node.statements),()=>node.statements.forEach(visit));return;}
  if(ts.isCaseBlock(node)){scoped(lexicalNames(node.clauses.flatMap(row=>[...row.statements])),()=>ts.forEachChild(node,visit));return;}
  if(ts.isCatchClause(node)){const names=new Set<string>();if(node.variableDeclaration)bindingNames(node.variableDeclaration.name,names);scoped(names,()=>{if(node.variableDeclaration){visitBinding(node.variableDeclaration.name);visit(node.variableDeclaration.initializer);}visit(node.block);});return;}
  if(ts.isForStatement(node)||ts.isForInStatement(node)||ts.isForOfStatement(node)){loopScope(node.initializer,node);return;}
  if(ts.isVariableDeclaration(node)){visitBinding(node.name);visit(node.initializer);return;}
  ts.forEachChild(node,visit);
 }
 visit(root);
 return{free,meta};
}

/** 🗂️ The top-level bindings of a module: its value imports and its function, class, enum and variable declarations. */
function topLevel(sourceFile:ts.SourceFile):{readonly imports:ReadonlyMap<string,PortImportV1>;readonly declarations:ReadonlyMap<string,ts.Statement>}{
 const imports=new Map<string,PortImportV1>(),declarations=new Map<string,ts.Statement>();
 for(const row of sourceFile.statements){
  if(ts.isImportDeclaration(row)){
   const clause=row.importClause,specifier=(row.moduleSpecifier as ts.StringLiteral).text;
   if(!clause||clause.isTypeOnly)continue;
   const attributes=Object.fromEntries((row.attributes?.elements??[]).map(item=>[ts.isIdentifier(item.name)?item.name.text:(item.name as ts.StringLiteral).text,(item.value as ts.StringLiteral).text]));
   const add=(local:string,imported:string):void=>{imports.set(local,{local,specifier,imported,attributes});};
   if(clause.name)add(clause.name.text,"default");
   const named=clause.namedBindings;
   if(named&&ts.isNamespaceImport(named))add(named.name.text,"*");
   else if(named)for(const item of named.elements)if(!item.isTypeOnly)add(item.name.text,(item.propertyName??item.name).text);
  }else if(hasDeclare(row))continue;
  else if(ts.isFunctionDeclaration(row)&&row.name&&row.body)declarations.set(row.name.text,row);
  else if((ts.isClassDeclaration(row)||ts.isEnumDeclaration(row))&&row.name)declarations.set(row.name.text,row);
  else if(ts.isVariableStatement(row)){const names=new Set<string>();for(const item of row.declarationList.declarations)bindingNames(item.name,names);for(const name of names)declarations.set(name,row);}
 }
 return{imports,declarations};
}

const sorted=(values:Iterable<string>):string[]=>[...values].sort((left,right)=>left<right?-1:left>right?1:0);

function analyze(source:string,fileName:string,request:PortSourceV1):Analysis{
 const names=request.names??[request.name!],label=request.label??fileName,subject=names.join(", "),sourceFile=ts.createSourceFile(fileName,source,ts.ScriptTarget.Latest,true,ts.ScriptKind.TS),{imports,declarations}=topLevel(sourceFile),strict=request.ports??[],overrides=new Set([...strict,...(request.shared??[]).filter(name=>!names.includes(name))]);
 for(const name of names)if(!declarations.has(name))throw refusePortExtractionV1("missing","target.missing",{module:label,name});
 for(const name of strict)if(names.includes(name))throw refusePortExtractionV1("invalid","port.target",{module:label,name,identifier:name});
 const roots=new Set(names.map(name=>declarations.get(name)!)),included=new Set<ts.Statement>(roots),queue=[...roots],used=new Set<string>(),usedImports=new Map<string,PortImportV1>(),globals=new Set<string>(),unresolved=new Set<string>(),copied=new Set<string>(),direct=new Set<string>();let meta=false;
 while(queue.length>0){
  const statement=queue.pop()!,{free,meta:reads}=freeOf(statement);
  if(roots.has(statement))for(const name of free)direct.add(name);
  meta=meta||reads;
  for(const name of free){
   const declaration=declarations.get(name),imported=imports.get(name);
   if(overrides.has(name))used.add(name);
   else if(declaration){if(!included.has(declaration)){included.add(declaration);queue.push(declaration);}if(!roots.has(declaration))copied.add(name);}
   else if(imported)usedImports.set(name,imported);
   else if(name in globalThis)globals.add(name);
   else unresolved.add(name);
  }
 }
 if(unresolved.size>0)throw refusePortExtractionV1("missing","identifier.unresolved",{module:label,name:subject,identifier:sorted(unresolved).join(", ")});
 const idle=sorted(strict).filter(name=>!used.has(name));
 if(idle.length>0)throw refusePortExtractionV1("invalid","port.unused",{module:label,name:subject,identifier:idle.join(", ")});
 const plan:PortPlanV1={free:sorted(direct),imports:sorted(usedImports.keys()).map(name=>usedImports.get(name)!),declarations:sorted(copied),globals:sorted(globals),overridden:sorted(used)};
 return{plan,sourceFile,included:[...included].sort((left,right)=>left.pos-right.pos),imports:plan.imports,meta,label,names};
}

/** 🧭️ Plans one extraction without evaluating anything: which free identifiers the named top-level function needs, and whether each is an import, a copied top-level declaration, a global or a supplied port. Refuses an unresolved identifier, an unused port and a missing function by name. */
export function planPortExtractionV1(request:PortSourceV1):PortPlanV1{
 return analyze(request.source,request.label??"module.ts",request).plan;
}

interface Edit{from:number;to:number;text:string}

const edited=(sourceFile:ts.SourceFile,node:ts.Node,edits:Edit[]):string=>{
 const base=node.getStart(sourceFile);let text=node.getText(sourceFile);
 for(const edit of edits.sort((left,right)=>right.from-left.from))text=text.slice(0,edit.from-base)+edit.text+text.slice(edit.to-base);
 return text;
};

const bindingEdits=(sourceFile:ts.SourceFile,root:ts.Node,file:string):Edit[]=>{
 const edits:Edit[]=[];
 const walk=(node:ts.Node):void=>{
  if(ts.isMetaProperty(node)&&node.keywordToken===ts.SyntaxKind.ImportKeyword){edits.push({from:node.getStart(sourceFile),to:node.getEnd(),text:META_PARAMETER});return;}
  const first=ts.isCallExpression(node)&&node.expression.kind===ts.SyntaxKind.ImportKeyword?node.arguments[0]:undefined;
  if(first&&ts.isStringLiteralLike(first))edits.push({from:first.getStart(sourceFile),to:first.getEnd(),text:JSON.stringify(resolveSpecifier(first.text,file))});
  ts.forEachChild(node,walk);
 };
 walk(root);
 return edits;
};

const patternEdits=(sourceFile:ts.SourceFile,name:ts.BindingName,overridden:ReadonlySet<string>,next:()=>string):Edit[]=>{
 if(ts.isIdentifier(name))return[];
 const edits:Edit[]=[];
 for(const element of name.elements){
  if(!ts.isBindingElement(element))continue;
  const target=element.name;
  if(!ts.isIdentifier(target)){edits.push(...patternEdits(sourceFile,target,overridden,next));continue;}
  if(!overridden.has(target.text))continue;
  const alias=next();
  edits.push({from:target.getStart(sourceFile),to:target.getEnd(),text:ts.isObjectBindingPattern(name)&&!element.propertyName&&!element.dotDotDotToken?target.text+": "+alias:alias});
 }
 return edits;
};

const render=(sourceFile:ts.SourceFile,statement:ts.Statement,file:string,overridden:ReadonlySet<string>,next:()=>string):string=>{
 if(ts.isVariableStatement(statement)){
  const list=statement.declarationList,keyword=list.flags&ts.NodeFlags.Const?"const":list.flags&ts.NodeFlags.Let?"let":"var",kept=list.declarations.filter(row=>{const names=new Set<string>();bindingNames(row.name,names);return![...names].every(name=>overridden.has(name));});
  return keyword+" "+kept.map(row=>edited(sourceFile,row,[...bindingEdits(sourceFile,row,file),...patternEdits(sourceFile,row.name,overridden,next)])).join(",")+";";
 }
 const edits=bindingEdits(sourceFile,statement,file);
 if(ts.canHaveModifiers(statement))for(const row of ts.getModifiers(statement)??[])if(row.kind===ts.SyntaxKind.ExportKeyword||row.kind===ts.SyntaxKind.DefaultKeyword)edits.push({from:row.getStart(sourceFile),to:row.getEnd()+1,text:""});
 return edited(sourceFile,statement,edits);
};

function resolveSpecifier(specifier:string,file:string):string{
 if(specifier.startsWith("node:")||specifier.startsWith("bun:"))return specifier;
 if(specifier.startsWith(".")||specifier.startsWith("/"))return new URL(specifier,pathToFileURL(file).href).href;
 const bun=(globalThis as {Bun?:{resolveSync(specifier:string,parent:string):string}}).Bun;
 return pathToFileURL(bun?bun.resolveSync(specifier,dirname(file)):createRequire(pathToFileURL(file)).resolve(specifier)).href;
}

const requireOf=createRequire(import.meta.url);

const importFailure=(analysis:Analysis,row:PortImportV1,error:unknown)=>refusePortExtractionV1("failed","import.failed",{module:analysis.label,identifier:row.local,specifier:row.specifier,reason:error instanceof Error?error.message:String(error)});

const member=(namespace:Record<string,unknown>,row:PortImportV1,analysis:Analysis):unknown=>{
 if(row.imported==="*")return namespace;
 if(!(row.imported in namespace))throw refusePortExtractionV1("missing","import.missing",{module:analysis.label,identifier:row.local,specifier:row.specifier,imported:row.imported});
 return namespace[row.imported];
};

async function load(row:PortImportV1,analysis:Analysis,file:string):Promise<unknown>{
 const specifier=resolveSpecifier(row.specifier,file);
 let namespace:Record<string,unknown>;
 try{namespace=Object.keys(row.attributes).length>0?await import(specifier,{with:row.attributes}):await import(specifier);}catch(error){throw importFailure(analysis,row,error);}
 return member(namespace,row,analysis);
}

function loadSync(row:PortImportV1,analysis:Analysis,file:string):unknown{
 const specifier=resolveSpecifier(row.specifier,file);
 let namespace:Record<string,unknown>;
 try{
  const loaded=requireOf(specifier.startsWith("file:")?fileURLToPath(specifier):specifier);
  namespace=loaded?.[Symbol.toStringTag]==="Module"?loaded:{...(row.attributes.type==="json"?{}:loaded),default:loaded};
 }catch(error){throw importFailure(analysis,row,error);}
 return member(namespace,row,analysis);
}

const AsyncFunction=Object.getPrototypeOf(async function(){}).constructor as new(...parameters:string[])=>(...values:unknown[])=>Promise<unknown>;

const compileWith=(code:string,compiler:PortCompilerV1|PortTranspilerV1):string|Promise<string>=>{
 if(typeof compiler==='function')return compiler(code);
 if(compiler==="bun"){
  const bun=(globalThis as {Bun?:{Transpiler:new(options:{loader:"ts"})=>{transformSync(code:string):string}}}).Bun;
  if(!bun)throw refusePortExtractionV1("unsupported","compiler.unavailable",{compiler});
  return new bun.Transpiler({loader:"ts"}).transformSync(code);
 }
 return ts.transpileModule(code,{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText;
};

type Extraction=Omit<PortExtractionV1,"name">&{readonly names:readonly string[];readonly result:"one"|"many"};

interface Prepared{readonly file:string;readonly analysis:Analysis;readonly values:Map<string,unknown>;readonly overridden:ReadonlySet<string>;readonly text:string}

function prepare(request:Extraction):Prepared{
 let counter=0;
 const file=typeof request.module!=="string"?fileURLToPath(request.module.href):request.module.startsWith("file:")?fileURLToPath(request.module):request.module;
 let source:string;
 try{source=request.source??readFileSync(file,"utf8");}catch(error){throw refusePortExtractionV1("missing","source.unreadable",{module:file,reason:error instanceof Error?error.message:String(error)});}
 const ports=request.ports??{},shared=request.shared??{},analysis=analyze(source,file,{source,names:request.names,label:file,ports:Object.keys(ports),shared:Object.keys(shared)}),values=new Map<string,unknown>(),overridden=new Set(analysis.plan.overridden);
 for(const name of overridden)values.set(name,name in ports?ports[name]:shared[name]);
 return{file,analysis,values,overridden,text:analysis.included.map(row=>render(analysis.sourceFile,row,file,overridden,()=>"__portIgnored"+counter++)).join("\n")};
}

function bind(prepared:Prepared,compiled:string,request:Extraction):{readonly names:string[];readonly body:string}{
 const{file,analysis,values}=prepared;
 if(analysis.meta)values.set(META_PARAMETER,Object.freeze({url:pathToFileURL(file).href,dir:dirname(file),dirname:dirname(file),file,filename:file,path:file}));
 return{names:[...values.keys()],body:`"use strict";\n${compiled}\nreturn ${request.result==="one"?request.names[0]:"{"+request.names.join(",")+"}"};`};
}

async function extract(request:Extraction):Promise<unknown>{
 const prepared=prepare(request);
 for(const row of prepared.analysis.imports)if(!prepared.values.has(row.local))prepared.values.set(row.local,await load(row,prepared.analysis,prepared.file));
 const{names,body}=bind(prepared,await compileWith(prepared.text,request.compiler??"typescript"),request);
 return new AsyncFunction(...names,body)(...names.map(name=>prepared.values.get(name)));
}

function extractSync(request:Extraction):unknown{
 const prepared=prepare(request);
 for(const row of prepared.analysis.imports)if(!prepared.values.has(row.local))prepared.values.set(row.local,loadSync(row,prepared.analysis,prepared.file));
 const compiled=compileWith(prepared.text,request.compiler??"typescript");
 if(typeof compiled!=="string")throw refusePortExtractionV1("unsupported","compiler.asynchronous",{module:prepared.analysis.label,name:request.names.join(", ")});
 const{names,body}=bind(prepared,compiled,request);
 try{return new Function(...names,body)(...names.map(name=>prepared.values.get(name)));}
 catch(error){
  if(error instanceof SyntaxError&&/\bawait\b/u.test(compiled))throw refusePortExtractionV1("unsupported","extraction.asynchronous",{module:prepared.analysis.label,name:request.names.join(", ")});
  throw error;
 }
}

/** 🔌️ Extracts one top-level function of a product module and binds every free identifier from the module itself: imports are loaded for real, top-level helpers are copied along (a top-level `await` of the module is honoured), relative dynamic imports resolve against the module, globals stay global. `ports` replaces only the identifiers the test fakes; a port the function does not use, a function that is missing and an identifier that cannot be resolved refuse by name with the module. @see https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Function/Function */
export async function extractPortedFunctionV1<T=(...args:any[])=>any>(request:PortExtractionV1):Promise<T>{
 return await extract({...request,names:[request.name],result:"one"}) as T;
}

/** 🔌️ Extracts several top-level functions of one product module into one shared scope, so module-level state is created once and seen by all of them; the ports follow the rules of {@link extractPortedFunctionV1}. */
export async function extractPortedFunctionsV1<T extends Record<string,unknown>=Record<string,(...args:any[])=>any>>(request:PortsExtractionV1):Promise<T>{
 return await extract({...request,result:"many"}) as T;
}

/** 🔌️ The synchronous form of {@link extractPortedFunctionV1} for harnesses that build their function inside a synchronous port: imports load through the synchronous module loader, the compiler must be synchronous, and a module with a top-level `await` is refused. */
export function extractPortedFunctionSyncV1<T=(...args:any[])=>any>(request:PortExtractionV1):T{
 return extractSync({...request,names:[request.name],result:"one"}) as T;
}

/** 🔌️ The synchronous form of {@link extractPortedFunctionsV1}. */
export function extractPortedFunctionsSyncV1<T extends Record<string,unknown>=Record<string,(...args:any[])=>any>>(request:PortsExtractionV1):T{
 return extractSync({...request,result:"many"}) as T;
}
