/** 🧭️ Tells which test files reach the real machine, by following calls (TypeScript syntax only; nothing of the repository is run).
 *
 * usage: node reach.ts [--json] [--lang=en|de] [--root=<repository>] [--markers=<file>] <test file or run script>...
 * Exit 0: all clear, 1: at least one reaches, 2: at least one cannot be told and none reaches, 3: wrong call. Markers: `reach.json` beside this file.
 */
import {execFileSync} from "node:child_process";
import {existsSync,readFileSync,readdirSync,statSync} from "node:fs";
import {createRequire} from "node:module";
import {basename,dirname,extname,join,relative,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

const here=dirname(fileURLToPath(import.meta.url)),home=here.slice(0,here.search(/[\\/]\.🧬semio[\\/]/));
const ts=createRequire(join(home,"package.json"))("typescript");

type Language="en"|"de";
type Text=Readonly<Record<Language,string>>;
type Module={path:string;sf:any};
type Target={module:Module;node:any};
type Value=
 |{k:"str";s:Set<string>}|{k:"obj";p:Map<string,Value>;open:boolean}|{k:"list";items:Value[];open:boolean}
 |{k:"fn";target:Target}|{k:"ns";module:Module}|{k:"ext";name:string}|{k:"absent"|"maybe"|"given"|"forward"|"unknown"};
type Env=Map<any,Value>;
type Unit={module:Module;node:any;env:Env;certain:boolean;chain:string[];kind:"test"|"init"|"body";skip?:Set<any>;why?:Text;replaced?:Set<string>};
type Hit={kind:string;certain:boolean;chain:string[];reason:Text};
type Marker={kind:string;file?:string;name?:string;program?:string;module?:string;harmless?:string[];unless?:{argument:number;key?:string};when?:Text;reason:Text};
type Read={file:string;name:string;via?:string;reason:Text};
type Loader={file:string;name:string;module:number;names:number;ports:number};
type Spawner={file:string;name:string;program:number;args:number;fixed?:string};

const unknown:Value={k:"unknown"},absent:Value={k:"absent"};
const text=(...values:string[]):Value=>({k:"str",s:new Set(values)});
const only=(value:Value):string|undefined=>value.k==="str"&&value.s.size===1?[...value.s][0]:undefined;
const nfc=(value:string):string=>value.normalize("NFC");
const scriptFile=/\.(ts|tsx|mts|cts|js|mjs|cjs|jsx)$/;

const texts={
 unresolved:{en:"a module of this repository that cannot be found",de:"ein Modul dieses Repositorys, das nicht gefunden wird"},
 dynamic:{en:"an import whose path is computed",de:"ein Import, dessen Pfad berechnet wird"},
 program:{en:"starts a program it cannot read",de:"startet ein Programm, das nicht lesbar ist"},
 script:{en:"starts a script it cannot follow",de:"startet ein Skript, dem nicht gefolgt werden kann"},
 evaluated:{en:"runs code built at run time",de:"führt zur Laufzeit erzeugten Code aus"},
 handed:{en:"hands a marked program to a function it cannot follow",de:"übergibt ein markiertes Programm an eine Funktion, der nicht gefolgt werden kann"},
 table:{en:"which member of a table of backends runs is decided at run time",de:"welches Mitglied einer Backend-Tabelle läuft, wird erst zur Laufzeit entschieden"},
 port:{en:"whether the real port is replaced cannot be decided",de:"ob der echte Port ersetzt wird, ist nicht entscheidbar"},
 parse:{en:"a file that does not parse",de:"eine Datei, die sich nicht parsen lässt"},
 word:{en:"a word of the run script that cannot be read",de:"ein nicht lesbares Wort des Startskripts"},
 language:{en:"not a TypeScript or JavaScript test",de:"kein TypeScript- oder JavaScript-Test"},
 none:{en:"the script names no test file",de:"das Skript nennt keine Testdatei"},
 reaches:{en:"reaches",de:"erreicht"},clear:{en:"clear",de:"frei"},cannot:{en:"cannot tell",de:"nicht entscheidbar"},
 summary:{en:"files",de:"Dateien"},
} as const;

/** 📦️ The workspace packages of the repository by name, with their export tables. */
function workspacePackages(root:string):Map<string,{folder:string;exports:any;main?:string}>{
 const out=new Map<string,{folder:string;exports:any;main?:string}>();
 let workspaces:string[]=[];
 try{workspaces=JSON.parse(readFileSync(join(root,"package.json"),"utf8")).workspaces??[];}catch{return out;}
 for(const pattern of workspaces){
  const folders=pattern.endsWith("/*")?(existsSync(join(root,pattern.slice(0,-2)))?readdirSync(join(root,pattern.slice(0,-2))).map(name=>join(pattern.slice(0,-2),name)):[]):[pattern];
  for(const folder of folders){
   try{const row=JSON.parse(readFileSync(join(root,folder,"package.json"),"utf8"));out.set(row.name,{folder:join(root,folder),exports:row.exports,main:row.module??row.main});}catch{continue;}
  }
 }
 return out;
}

const sharedEffects=40_000;
const collection=/^(new (Weak)?(Map|Set)\b|\[\]|\{\})/;
type Effect=
 |{t:"push";unit:Omit<Unit,"chain">;tail:string[];key:string}
 |{t:"hit";marker:Marker;last:string;certain:boolean}
 |{t:"lose";place:string;why:Text}
 |{t:"member";name:string};

/** 🗺️ Loads modules and resolves specifiers, names and re-exports. */
class Repository{
 readonly root:string;
 readonly modules=new Map<string,Module|null>();
 readonly packages:ReturnType<typeof workspacePackages>;
 private resolved=new Map<string,string|null|undefined>();
 private found=new Map<string,ReturnType<Repository["exported"]>>();
 private shorts=new Map<string,string>();
 /** 🧠️ What walking one function in one context does, shared by all files asked. */
 readonly effects=new Map<string,Effect[]>();
 private ids=new WeakMap<object,number>();
 private next=0;
 readonly named=new WeakMap<object,unknown>();
 readonly labels=new WeakMap<object,string>();
 readonly tables=new WeakMap<object,boolean>();
 id(node:object):number{let id=this.ids.get(node);if(id===undefined)this.ids.set(node,id=++this.next);return id;}
 constructor(root:string){this.root=resolve(root);this.packages=workspacePackages(this.root);}
 short(path:string):string{let out=this.shorts.get(path);if(out===undefined)this.shorts.set(path,out=nfc(relative(this.root,path).split("\\").join("/")));return out;}
 load(path:string,code?:string):Module|null{
  const key=nfc(path);
  if(this.modules.has(key))return this.modules.get(key)!;
  let module:Module|null=null;
  try{
   const source=code??readFileSync(path,"utf8"),kind=/\.(tsx|jsx)$/.test(path)?ts.ScriptKind.TSX:/\.[mc]?js$/.test(path)?ts.ScriptKind.JS:ts.ScriptKind.TS;
   const sf=ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true,kind);
   if(!sf.parseDiagnostics?.length)module={path,sf};
  }catch{module=null;}
  this.modules.set(key,module);
  return module;
 }
 file(base:string):string|undefined{
  for(const candidate of [base,...["ts","tsx","mts","mjs","js"].map(e=>base+"."+e),...["index.ts","index.mjs","index.js","🟦️.ts"].map(n=>join(base,n))])
   try{if(statSync(candidate).isFile())return candidate;}catch{continue;}
  return undefined;
 }
 /** 🧷️ A path, `null` for something outside the repository, `undefined` for something of it that is not found. */
 path(specifier:string,from:string):string|null|undefined{
  const key=specifier+"\n"+dirname(from);
  if(!this.resolved.has(key))this.resolved.set(key,this.resolvePath(specifier,from));
  return this.resolved.get(key);
 }
 private resolvePath(specifier:string,from:string):string|null|undefined{
  if(specifier.startsWith("file:"))return this.file(fileURLToPath(specifier));
  if(specifier.startsWith(".")||specifier.startsWith("/"))return this.file(resolve(dirname(from),specifier.split("?")[0]!));
  const parts=specifier.split("/"),name=specifier.startsWith("@")?parts.slice(0,2).join("/"):parts[0]!,found=this.packages.get(name);
  if(!found)return specifier.startsWith("@semio")?undefined:null;
  const rest=specifier.slice(name.length),key="."+rest,exports=found.exports;
  const pick=(row:any):string|undefined=>typeof row==="string"?row:row&&typeof row==="object"?pick(row.bun??row.import??row.default??row.node??Object.values(row)[0]):undefined;
  if(exports===undefined)return this.file(join(found.folder,rest||found.main||"index"));
  if(typeof exports==="string")return rest?undefined:this.file(join(found.folder,exports));
  if(exports[key]!==undefined){const target=pick(exports[key]);return target?this.file(join(found.folder,target)):undefined;}
  for(const [pattern,row] of Object.entries(exports)){
   const [head,tail]=pattern.split("*");
   if(tail!==undefined&&key.startsWith(head!)&&key.endsWith(tail)){const target=pick(row);if(target)return this.file(join(found.folder,target.replace("*",key.slice(head!.length,key.length-tail.length))));}
  }
  return rest||!exports.import&&!exports.default?undefined:this.file(join(found.folder,pick(exports)!));
 }
 /** 📤️ Where an exported name is declared, through re-exports and export lists. */
 exported(module:Module,name:string,seen=new Set<string>()):Target|{namespace:Module}|{external:string}|undefined{
  const mark=module.path+"#"+name;
  if(this.found.has(mark))return this.found.get(mark);
  const found=this.search(module,name,mark,seen);
  if(found||seen.size===1)this.found.set(mark,found);
  return found;
 }
 private search(module:Module,name:string,mark:string,seen:Set<string>):ReturnType<Repository["exported"]>{
  if(seen.has(mark))return undefined;
  seen.add(mark);
  const stars:string[]=[];
  const follow=(specifier:string,inner:string):ReturnType<Repository["exported"]>=>{
   const path=this.path(specifier,module.path);
   if(path===null)return {external:specifier+"."+inner};
   const next=path&&scriptFile.test(path)?this.load(path):null;
   return next?inner==="*"?{namespace:next}:this.exported(next,inner,seen):undefined;
  };
  for(const statement of module.sf.statements){
   const modifiers=ts.canHaveModifiers(statement)?ts.getModifiers(statement)??[]:[];
   const is=(kind:number)=>modifiers.some((m:any)=>m.kind===kind);
   if(ts.isExportAssignment(statement)&&name==="default")return {module,node:statement.expression};
   if(is(ts.SyntaxKind.ExportKeyword)){
    if(is(ts.SyntaxKind.DefaultKeyword)&&name==="default")return {module,node:statement};
    if(ts.isVariableStatement(statement)){for(const declaration of statement.declarationList.declarations){const found=binding(declaration,name);if(found)return {module,node:found};}}
    else if(statement.name?.text===name)return {module,node:statement};
   }
   if(ts.isExportDeclaration(statement)&&!statement.isTypeOnly){
    const specifier=statement.moduleSpecifier?.text,clause=statement.exportClause;
    if(!clause){if(specifier)stars.push(specifier);continue;}
    if(ts.isNamespaceExport(clause)){if(clause.name.text===name)return follow(specifier,"*");continue;}
    for(const element of clause.elements)if(element.name.text===name){
     const inner=(element.propertyName??element.name).text;
     if(specifier)return follow(specifier,inner);
     const local=declarations(module.sf).get(inner);
     const declared=local?this.declared(module,local):undefined;
     return declared&&"data" in declared?{external:"data"}:declared;
    }
   }
  }
  for(const specifier of stars){const found=follow(specifier,name);if(found&&!("external" in found))return found;}
  return undefined;
 }
 /** 🔗️ A top declaration as a target; an import is followed to its origin. */
 declared(module:Module,node:any):Target|{namespace:Module}|{external:string}|{data:string}|undefined{
  const imported=importOf(node);
  if(!imported)return {module,node};
  const path=this.path(imported.specifier,module.path);
  if(path===null)return {external:imported.specifier.replace(/^node:/,"")+(imported.name==="*"?"":"."+imported.name)};
  if(path===undefined)return undefined;
  if(!scriptFile.test(path))return path.endsWith(".json")&&imported.name==="default"?{data:path}:{external:"data"};
  const next=this.load(path);
  return next?imported.name==="*"?{namespace:next}:this.exported(next,imported.name):undefined;
 }
}

/** 🔤️ The specifier and name an import declaration node brings in. */
function importOf(node:any):{specifier:string;name:string}|undefined{
 if(ts.isImportSpecifier(node))return {specifier:node.parent.parent.parent.moduleSpecifier.text,name:(node.propertyName??node.name).text};
 if(ts.isNamespaceImport(node))return {specifier:node.parent.parent.moduleSpecifier.text,name:"*"};
 if(ts.isImportClause(node))return {specifier:node.parent.moduleSpecifier.text,name:"default"};
 return undefined;
}
function binding(declaration:any,name:string):any{
 if(ts.isIdentifier(declaration.name))return declaration.name.text===name?declaration:undefined;
 for(const element of declaration.name.elements){if(ts.isOmittedExpression(element))continue;const found=binding(element,name);if(found)return found;}
 return undefined;
}
const scopes=new WeakMap<object,Map<string,any>>();
/** 📇️ The names one scope node declares. */
function declarations(scope:any):Map<string,any>{
 let out=scopes.get(scope);
 if(out)return out;
 out=new Map<string,any>();
 const add=(name:any,node:any):void=>{
  if(!name)return;
  if(ts.isIdentifier(name)){out!.set(name.text,node);return;}
  for(const element of name.elements)if(!ts.isOmittedExpression(element))add(element.name,element);
 };
 if(ts.isFunctionLike(scope)){for(const parameter of scope.parameters)add(parameter.name,parameter);if(scope.name&&ts.isFunctionExpression(scope))add(scope.name,scope);}
 else if(ts.isForStatement(scope)||ts.isForOfStatement(scope)||ts.isForInStatement(scope)){const list=scope.initializer;if(list&&ts.isVariableDeclarationList(list))for(const d of list.declarations)add(d.name,d);}
 else if(ts.isCatchClause(scope)){if(scope.variableDeclaration)add(scope.variableDeclaration.name,scope.variableDeclaration);}
 else for(const statement of ts.isCaseBlock(scope)?scope.clauses.flatMap((c:any)=>[...c.statements]):scope.statements??[]){
  if(ts.isVariableStatement(statement))for(const d of statement.declarationList.declarations)add(d.name,d);
  else if(ts.isFunctionDeclaration(statement)||ts.isClassDeclaration(statement)||ts.isEnumDeclaration(statement)){if(!statement.body&&ts.isFunctionDeclaration(statement))continue;add(statement.name,statement);}
  else if(ts.isImportDeclaration(statement)&&statement.importClause&&!statement.importClause.isTypeOnly){
   const clause=statement.importClause,named=clause.namedBindings;
   if(clause.name)add(clause.name,clause);
   if(named){if(ts.isNamespaceImport(named))add(named.name,named);else for(const element of named.elements)if(!element.isTypeOnly)add(element.name,element);}
  }
 }
 scopes.set(scope,out);
 return out;
}
const looked=new WeakMap<object,any>();
function lookup(identifier:any):any{
 if(!looked.has(identifier))looked.set(identifier,declaredAt(identifier));
 return looked.get(identifier);
}
function declaredAt(identifier:any):any{
 const name=identifier.text;
 for(let scope=identifier.parent;scope;scope=scope.parent)
  if(ts.isSourceFile(scope)||ts.isBlock(scope)||ts.isModuleBlock(scope)||ts.isCaseBlock(scope)||ts.isFunctionLike(scope)||ts.isForStatement(scope)||ts.isForOfStatement(scope)||ts.isForInStatement(scope)||ts.isCatchClause(scope)){
   const found=declarations(scope).get(name);
   if(found)return found;
  }
 return undefined;
}
/** 🏷️ The name a declaration or a function bound to a constant goes by. */
const nameOf=(node:any):string|undefined=>node.name&&ts.isIdentifier(node.name)?node.name.text:(ts.isArrowFunction(node)||ts.isFunctionExpression(node))&&ts.isVariableDeclaration(node.parent)&&ts.isIdentifier(node.parent.name)?node.parent.name.text:undefined;
const topLevel=(node:any):boolean=>{for(let at=node.parent;at;at=at.parent){if(ts.isSourceFile(at))return true;if(ts.isFunctionLike(at)||ts.isBlock(at))return false;}return true;};
const isReference=(node:any):boolean=>{
 const parent=node.parent;
 if(ts.isPropertyAccessExpression(parent))return parent.expression===node;
 if(ts.isShorthandPropertyAssignment(parent))return true;
 if(ts.isBindingElement(parent))return parent.initializer===node;
 if((ts.isPropertyAssignment(parent)||ts.isVariableDeclaration(parent)||ts.isParameter(parent)||ts.isPropertyDeclaration(parent)||ts.isEnumMember(parent))&&parent.name===node)return false;
 if(ts.isFunctionLike(parent)||ts.isClassLike(parent))return parent.name!==node;
 return !(ts.isLabeledStatement(parent)||ts.isBreakStatement(parent)||ts.isContinueStatement(parent)||ts.isJsxAttribute(parent)||ts.isMetaProperty(parent));
};
const paramDerived=(value:Value):boolean=>value.k==="absent"||value.k==="maybe"||value.k==="given"||value.k==="forward";

/** 🔎️ Follows the calls of one test file. */
class Trace{
 readonly repository:Repository;
 readonly markers:Marker[];
 readonly spawners:Spawner[];
 readonly namers:string[];
 readonly read:Read[];
 readonly mains:string[];
 readonly loaders:Loader[];
 readonly hits:Hit[]=[];
 readonly lost:{chain:string[];why:Text}[]=[];
 private queue:Unit[]=[];
 private later:Unit[]=[];
 private seen=new Set<string>();
 private contexts=new Map<any,Set<string>>();
 private members=new Set<string>();
 private waiting=new Map<string,{node:any;unit:Unit}[]>();
 private record:{effects:Effect[];depth:number;shared:boolean}|undefined;
 private registries=new Map<any,{module:Module;nodes:any[]}[]>();
 private memo=new WeakMap<Env,Map<object,Value>>();
 private constants=new WeakMap<object,Value>();
 constructor(repository:Repository,table:{markers:Marker[];spawners:Spawner[];namers:string[];read?:Read[];mains?:string[];loaders?:Loader[]}){this.read=table.read??[];this.mains=table.mains??[];this.loaders=table.loaders??[];this.repository=repository;this.markers=table.markers.map(m=>m.file?{...m,file:nfc(m.file)}:m);this.spawners=table.spawners.map(m=>({...m,file:nfc(m.file)}));this.namers=table.namers;}

 run(path:string):void{
  const module=this.repository.load(path);
  if(!module){this.lost.push({chain:[this.repository.short(path)],why:texts.parse});return;}
  this.file(module,[],true,"test");
  for(let unit;(unit=this.queue.shift()??this.later.shift());)this.step(unit);
 }
 private push(unit:Unit,key:string):void{
  if(this.record){const {chain,...rest}=unit;this.record.effects.push({t:"push",unit:rest,tail:chain.slice(this.record.depth),key});}
  if(this.seen.has(key)||unit.certain===false&&this.seen.has(key.replace(/\?$/,"")))return;
  this.seen.add(key);
  (unit.certain?this.queue:this.later).push(unit);
 }
 private id(node:object):number{return this.repository.id(node);}
 private file(module:Module,from:string[],certain:boolean,kind:"test"|"init"):void{
  this.push({module,node:module.sf,env:new Map(),certain,chain:[...from,this.repository.short(module.path)],kind},`${kind}:${this.id(module.sf)}${certain?"":"?"}`);
 }
 private label(module:Module,node:any):string{
  let out=this.repository.labels.get(node);
  if(out===undefined)this.repository.labels.set(node,out=this.spell(module,node));
  return out;
 }
 private spell(module:Module,node:any):string{
  const named=node.name&&ts.isIdentifier(node.name)?node.name.text:node.parent?.name&&ts.isIdentifier(node.parent.name)?node.parent.name.text:ts.isMethodDeclaration(node)?node.name.getText():"λ";
  return `${this.repository.short(module.path)}:${module.sf.getLineAndCharacterOfPosition(node.getStart(module.sf)).line+1} ${named}`;
 }
 private signature(value:Value,depth=0):string{
  if(value.k==="str")return [...value.s].sort().join("|");
  if(value.k==="fn")return "f"+this.id(value.target.node);
  if(value.k==="ext")return "e"+value.name;
  if(value.k==="obj")return depth>2?"{}":"{"+[...value.p].map(([k,v])=>k+":"+this.signature(v,depth+1)).join(",")+(value.open?"…":"")+"}";
  if(value.k==="list")return depth>2?"[]":"["+value.items.map(v=>this.signature(v,depth+1)).join(",")+"]";
  return value.k;
 }
 private enter(target:Target,env:Env,from:Unit,certain:boolean):void{
  const {module,node}=target;
  let signature=[...env.values()].map(v=>this.signature(v)).join(";");
  const known=this.contexts.get(node)??new Set<string>();
  this.contexts.set(node,known);
  if(!known.has(signature)&&known.size>=6){signature="";env=new Map();}
  known.add(signature);
  this.push({module,node,env,certain,chain:[...from.chain,this.label(module,node)],kind:"body",skip:from.skip,why:certain?undefined:from.why,replaced:from.replaced},`body:${this.id(node)}:${signature}${from.skip?"-":""}${from.replaced?[...from.replaced].join():""}${certain?"":"?"}`);
 }
 private marker(target:Target):Marker|undefined{
  const name=nameOf(target.node);
  if(!name||!topLevel(target.node))return undefined;
  const file=this.repository.short(target.module.path);
  return this.markers.find(m=>m.name===name&&m.file===file);
 }
 private spawner(target:Target):Spawner|undefined{
  const name=nameOf(target.node);
  if(!name)return undefined;
  const file=this.repository.short(target.module.path);
  return this.spawners.find(m=>m.name===name&&m.file===file);
 }
 private hit(marker:Marker,unit:Unit,last:string,certain=unit.certain):void{
  this.record?.effects.push({t:"hit",marker,last,certain});
  if(marker.when){certain=false;marker={...marker,reason:marker.when,when:undefined};unit={...unit,why:marker.reason};}
  if(!certain&&marker.reason!==texts.handed)marker={...marker,reason:unit.why??texts.port};
  if(!this.hits.some(h=>h.kind===marker.kind&&(h.certain||!certain)))this.hits.push({kind:marker.kind,certain,chain:[...unit.chain,last],reason:marker.reason});
 }
 private lose(unit:Unit,node:any,why:Text):void{
  if(this.vouched(unit,node))return;
  const place=`${this.repository.short(unit.module.path)}:${unit.module.sf.getLineAndCharacterOfPosition(node.getStart(unit.module.sf)).line+1} ${node.getText(unit.module.sf).slice(0,80).replace(/\s+/g," ")}`;
  this.lostAt(unit.chain,place,why);
 }

 /** 🤝️ A start inside a declaration the marker list vouches for, reached the way it says. */
 private vouched(unit:Unit,node:any):boolean{
  let at=node;
  while(at.parent&&!ts.isSourceFile(at.parent))at=at.parent;
  const names=ts.isVariableStatement(at)?at.declarationList.declarations.map((d:any)=>d.name.getText()):[at.name?.text];
  const file=this.repository.short(unit.module.path);
  return this.read.some(row=>nfc(row.file)===file&&names.includes(row.name)&&(!row.via||unit.chain.some(step=>step.endsWith(" "+row.via))));
 }
 private lostAt(chain:string[],place:string,why:Text):void{
  this.record?.effects.push({t:"lose",place,why});
  if(!this.lost.some(l=>l.chain.at(-1)===place))this.lost.push({chain:[...chain,place],why});
 }

 value(node:any,unit:Unit,depth=0):Value{
  if(!node||depth>24)return unknown;
  const go=(n:any)=>this.value(n,unit,depth+1);
  if(ts.isStringLiteralLike(node))return text(node.text);
  if(ts.isParenthesizedExpression(node)||ts.isAsExpression(node)||ts.isNonNullExpression(node)||ts.isSatisfiesExpression(node)||ts.isAwaitExpression(node))return go(node.expression);
  if(ts.isTemplateExpression(node)){
   let out=node.head.text;
   for(const span of node.templateSpans){const part=only(go(span.expression));if(part===undefined)return unknown;out+=part+span.literal.text;}
   return text(out);
  }
  if(ts.isArrayLiteralExpression(node)){
   const items:Value[]=[];let open=false;
   for(const element of node.elements){
    if(ts.isSpreadElement(element)){const inner=go(element.expression);if(inner.k==="list"){items.push(...inner.items);open||=inner.open;}else open=true;}
    else items.push(go(element));
   }
   return {k:"list",items,open};
  }
  if(ts.isObjectLiteralExpression(node)){
   const p=new Map<string,Value>();let open=false;
   for(const property of node.properties){
    if(ts.isSpreadAssignment(property)){const inner=go(property.expression);if(inner.k==="obj"){for(const [k,v] of inner.p)p.set(k,v);open||=inner.open;}else if(inner.k!=="absent")open=true;}
    else if(ts.isPropertyAssignment(property))p.set(property.name.text??property.name.getText(),go(property.initializer));
    else if(ts.isShorthandPropertyAssignment(property))p.set(property.name.text,go(property.name));
    else p.set(property.name.getText(),{k:"fn",target:{module:unit.module,node:property}});
   }
   return {k:"obj",p,open};
  }
  if(ts.isArrowFunction(node)||ts.isFunctionExpression(node)||ts.isClassExpression(node))return {k:"fn",target:{module:unit.module,node}};
  if(ts.isIdentifier(node))return this.named(node,unit,depth+1);
  if(ts.isPropertyAccessExpression(node)){
   const written=node.getText(unit.module.sf);
   if(written==="process.platform")return text("darwin");
   if(written==="process.execPath")return text("bun");
   if(written==="import.meta.dirname"||written==="import.meta.dir")return text(dirname(unit.module.path));
   if(written==="import.meta.filename"||written==="import.meta.path")return text(unit.module.path);
   if(written==="import.meta.url")return text(pathToFileURL(unit.module.path).href);
   return this.member(go(node.expression),node.name.text,depth+1);
  }
  if(ts.isElementAccessExpression(node)){
   const base=go(node.expression),index=node.argumentExpression;
   if(base.k==="list"&&ts.isNumericLiteral(index))return base.items[Number(index.text)]??(base.open?unknown:absent);
   const key=only(go(index));
   return key===undefined?paramDerived(base)?base:unknown:this.member(base,key,depth+1);
  }
  if(ts.isBinaryExpression(node)){
   const op=node.operatorToken.kind;
   if(op===ts.SyntaxKind.QuestionQuestionToken||op===ts.SyntaxKind.BarBarToken){
    const left=go(node.left);
    if(left.k==="absent")return go(node.right);
    if(left.k==="maybe"){const right=go(node.right);return right.k==="str"?right:left;}
    if(left.k==="unknown"){const right=go(node.right);return right.k==="unknown"?left:right;}
    return left;
   }
   if(op===ts.SyntaxKind.PlusToken){const a=only(go(node.left)),b=only(go(node.right));return a!==undefined&&b!==undefined?text(a+b):unknown;}
   return unknown;
  }
  if(ts.isConditionalExpression(node)){
   const truth=this.truth(node.condition,unit);
   if(truth!==undefined)return go(truth?node.whenTrue:node.whenFalse);
   const a=go(node.whenTrue),b=go(node.whenFalse);
   return a.k==="str"&&b.k==="str"?text(...a.s,...b.s):a.k===b.k?a:unknown;
  }
  if(ts.isNewExpression(node)&&node.expression.getText(unit.module.sf)==="URL"){
   const [path,base]=(node.arguments??[]).map((a:any)=>only(go(a)));
   try{return path!==undefined?text(new URL(path,base).href):unknown;}catch{return unknown;}
  }
  if(ts.isCallExpression(node)){
   if(node.expression.kind===ts.SyntaxKind.ImportKeyword){const module=this.imported(node,unit);return module?{k:"ns",module}:unknown;}
   if(node.expression.getText(unit.module.sf)==="Object.freeze")return go(node.arguments[0]);
   if(node.expression.getText(unit.module.sf)==="process.cwd")return text(this.repository.root);
   if(node.expression.getText(unit.module.sf)==="Promise.all")return go(node.arguments[0]);
   const callee=go(node.expression),args=node.arguments.map((a:any)=>only(go(a)));
   const name=callee.k==="ext"?callee.name:callee.k==="fn"?callee.target.node.name?.text??"":node.expression.getText(unit.module.sf);
   if((name==="path.join"||name==="path.resolve")&&args.every((a:any)=>a!==undefined))return text(name.endsWith("join")?join(...args as string[]):resolve(this.repository.root,...args as string[]));
   if(name==="path.dirname"&&args[0]!==undefined)return text(dirname(args[0]));
   if(name==="url.fileURLToPath"&&args[0]?.startsWith("file:"))return text(fileURLToPath(args[0]));
   if(this.namers.includes(name)&&args[0]!==undefined)return text(args[0]);
   return unknown;
  }
  return unknown;
 }
 private member(base:Value,key:string,depth:number):Value{
  if(base.k==="obj")return base.p.get(key)??(base.open?unknown:absent);
  if(base.k==="ext")return {k:"ext",name:base.name+"."+key};
  if(base.k==="ns")return this.of(this.repository.exported(base.module,key),depth);
  if(base.k==="list"&&key==="length")return unknown;
  return base.k==="given"?{k:"maybe"}:paramDerived(base)?base:unknown;
 }
 private of(found:ReturnType<Repository["declared"]>,depth:number):Value{
  if(!found)return unknown;
  if("data" in found){try{return dataValue(JSON.parse(readFileSync(found.data,"utf8")),0);}catch{return unknown;}}
  if("namespace" in found)return {k:"ns",module:found.namespace};
  if("external" in found)return {k:"ext",name:found.external.replace(/^path\.(posix|win32)\./,"path.")};
  const {module,node}=found;
  if(ts.isFunctionLike(node)||ts.isClassLike(node))return {k:"fn",target:found};
  const inner:Unit={module,node,env:new Map(),certain:true,chain:[],kind:"body"};
  if(ts.isVariableDeclaration(node))return node.initializer&&node.parent.flags&ts.NodeFlags.Const?this.constant(node,inner,depth+1):unknown;
  if(ts.isBindingElement(node))return this.element(node,inner,depth+1);
  return ts.isExpression(node)?this.value(node,inner,depth+1):unknown;
 }
 private element(node:any,unit:Unit,depth:number):Value{
  const found=this.destructured(node,unit,depth);
  return found.k==="absent"&&node.initializer?this.value(node.initializer,unit,depth+1):found;
 }
 /** 🧩️ What a destructured name receives before its own default. */
 private destructured(node:any,unit:Unit,depth:number):Value{
  const pattern=node.parent,owner=pattern.parent;
  const base=ts.isBindingElement(owner)?this.element(owner,unit,depth+1):ts.isParameter(owner)?this.parameter(owner,unit,depth+1):this.value(owner.initializer,unit,depth+1);
  if(node.dotDotDotToken)return paramDerived(base)?base:unknown;
  const found=ts.isArrayBindingPattern(pattern)?base.k==="list"?base.items[pattern.elements.indexOf(node)]??(base.open?unknown:absent):paramDerived(base)?base:unknown:this.member(base,(node.propertyName??node.name).text??"",depth);
  return found;
 }
 private parameter(node:any,unit:Unit,depth:number):Value{
  const then=node.parent.parent;
  if(then&&ts.isCallExpression(then)&&ts.isPropertyAccessExpression(then.expression)&&then.expression.name.text==="then"&&then.arguments[0]===node.parent){
   const promised=this.value(then.expression.expression,unit,depth+1);
   if(promised.k==="ns")return promised;
  }
  const found=unit.env.get(node)??{k:"forward"} as Value;
  return found.k==="absent"&&node.initializer?this.value(node.initializer,unit,depth+1):found;
 }
 private named(node:any,unit:Unit,depth:number):Value{
  const declaration=lookup(node);
  if(!declaration)return node.text==="undefined"?absent:node.text==="Bun"||node.text==="eval"||node.text==="Function"||node.text==="require"||node.text==="Worker"?{k:"ext",name:node.text}:unknown;
  if(ts.isParameter(declaration))return this.parameter(declaration,unit,depth);
  if(ts.isBindingElement(declaration))return this.element(declaration,unit,depth);
  if(importOf(declaration)){
   let known=this.repository.named.get(declaration) as Value|undefined;
   if(!known)this.repository.named.set(declaration,known=this.of(this.repository.declared(unit.module,declaration),depth));
   return known;
  }
  if(ts.isVariableDeclaration(declaration))return declaration.initializer&&declaration.parent.flags&ts.NodeFlags.Const?this.constant(declaration,unit,depth):unknown;
  return ts.isFunctionLike(declaration)||ts.isClassLike(declaration)?{k:"fn",target:{module:unit.module,node:declaration}}:unknown;
 }
 /** 🧊️ One constant is read once: at the top of a module for good, inside a body once per context. */
 private constant(declaration:any,unit:Unit,depth:number):Value{
  let table:{get(key:object):Value|undefined;set(key:object,value:Value):unknown}=this.constants;
  if(!topLevel(declaration)){let own=this.memo.get(unit.env);if(!own)this.memo.set(unit.env,own=new Map());table=own;}
  const known=table.get(declaration);
  if(known)return known;
  table.set(declaration,unknown);
  const found=this.value(declaration.initializer,unit,depth);
  table.set(declaration,found);
  return found;
 }
 private truth(node:any,unit:Unit):boolean|undefined{
  if(unit.kind==="init"&&(ts.isCallExpression(node)&&ts.isIdentifier(node.expression)&&this.mains.includes(node.expression.text)||node.getText(unit.module.sf)==="import.meta.main"))return false;
  if(ts.isParenthesizedExpression(node))return this.truth(node.expression,unit);
  if(ts.isPrefixUnaryExpression(node)&&node.operator===ts.SyntaxKind.ExclamationToken){const inner=this.truth(node.operand,unit);return inner===undefined?undefined:!inner;}
  if(!ts.isBinaryExpression(node))return undefined;
  const op=node.operatorToken.kind,K=ts.SyntaxKind;
  if(op===K.AmpersandAmpersandToken||op===K.BarBarToken){
   const a=this.truth(node.left,unit),b=this.truth(node.right,unit),stop=op===K.BarBarToken;
   return a===stop||b===stop?stop:a===!stop&&b===!stop?!stop:undefined;
  }
  const equal=op===K.EqualsEqualsEqualsToken||op===K.EqualsEqualsToken,differ=op===K.ExclamationEqualsEqualsToken||op===K.ExclamationEqualsToken;
  if(!equal&&!differ)return undefined;
  const a=only(this.value(node.left,unit)),b=only(this.value(node.right,unit));
  return a===undefined||b===undefined?undefined:(a===b)===equal;
 }
 private imported(call:any,unit:Unit):Module|undefined{
  const specifier=only(this.value(call.arguments[0],unit));
  if(specifier===undefined){this.lose(unit,call,texts.dynamic);return undefined;}
  const path=this.repository.path(specifier,unit.module.path);
  if(path===undefined){this.lose(unit,call,texts.unresolved);return undefined;}
  const module=path&&scriptFile.test(path)?this.repository.load(path):undefined;
  if(module===null)this.lose(unit,call,texts.parse);
  return module??undefined;
 }

 private step(unit:Unit):void{
  if(unit.kind==="test"||this.registries.has(unit.node)){this.walk(unit);return;}
  const key=`${unit.kind}:${unit.why===texts.table?"t":""}:${this.id(unit.node)}:${[...unit.env.values()].map(v=>this.signature(v)).join(";")}:${unit.certain}:${unit.skip?"-":""}:${unit.replaced?[...unit.replaced].join():""}`;
  const known=this.repository.effects.get(key);
  if(known){
   for(const effect of known){
    if(effect.t==="push")this.push({...effect.unit,chain:[...unit.chain,...effect.tail]},effect.key);
    else if(effect.t==="hit")this.hit(effect.marker,unit,effect.last,effect.certain);
    else if(effect.t==="lose")this.lostAt(unit.chain,effect.place,effect.why);
    else this.accessed(effect.name);
   }
   return;
  }
  const record={effects:[] as Effect[],depth:unit.chain.length,shared:true};
  this.record=record;
  this.walk(unit);
  this.record=undefined;
  if(!record.shared)return;
  if(this.repository.effects.size>=sharedEffects)this.repository.effects.clear();
  this.repository.effects.set(key,record.effects);
 }
 private walk(unit:Unit):void{
  const {node,kind}=unit;
  if(kind!=="body"){this.visit(node,unit,kind==="init");return;}
  if(ts.isFunctionLike(node)){
   for(const parameter of node.parameters){
    const found=unit.env.get(parameter)??{k:"forward"};
    if(parameter.initializer&&(found.k==="absent"||found.k==="maybe"||found.k==="forward"))this.visit(parameter.initializer,found.k==="absent"?unit:{...unit,certain:false},false);
    if(!ts.isIdentifier(parameter.name))this.visit(parameter.name,unit,false);
   }
   if(node.body)this.visit(node.body,unit,false);
  }else if(ts.isVariableDeclaration(node)){
   if(node.initializer)this.visit(node.initializer,unit,false);
   for(const row of this.registries.get(node)??[])for(const item of row.nodes)this.entry(item,{...unit,module:row.module,certain:false,why:texts.table});
  }else if(ts.isBindingElement(node)){let at=node;while(!ts.isVariableDeclaration(at)&&!ts.isParameter(at))at=at.parent;if(at.initializer)this.visit(at.initializer,unit,false);}
  else if(ts.isClassLike(node))ts.forEachChild(node,(child:any)=>this.visit(child,unit,false));
  else this.visit(node,unit,false);
 }

 /** 🚶️ `lazy` is the load of a module: only what runs then counts, not the bodies it declares. */
 private visit(node:any,unit:Unit,lazy:boolean):void{
  const K=ts.SyntaxKind,go=(n:any,u=unit,l=lazy)=>{if(n)this.visit(n,u,l);};
  if(ts.isTypeNode(node)&&!ts.isExpressionWithTypeArguments(node)||ts.isInterfaceDeclaration(node)||ts.isTypeAliasDeclaration(node))return;
  if(ts.isTypeOfExpression(node)&&!ts.isCallExpression(node.expression))return;
  if(ts.isImportDeclaration(node)||ts.isExportDeclaration(node)){
   const specifier=node.moduleSpecifier?.text,clause=node.importClause;
   if(!specifier||node.isTypeOnly||clause?.isTypeOnly||clause&&!clause.name&&clause.namedBindings?.elements?.length&&clause.namedBindings.elements.every((e:any)=>e.isTypeOnly))return;
   const path=this.repository.path(specifier,unit.module.path);
   if(path===undefined){this.lose(unit,node,texts.unresolved);return;}
   const module=path&&scriptFile.test(path)?this.repository.load(path):undefined;
   if(module===null)this.lose(unit,node,texts.parse);
   else if(module)this.file(module,unit.chain,unit.certain,"init");
   return;
  }
  if(lazy&&(ts.isFunctionDeclaration(node)||ts.isFunctionExpression(node)||ts.isArrowFunction(node)||ts.isMethodDeclaration(node)||ts.isConstructorDeclaration(node)||ts.isAccessor(node)))return;
  if(lazy&&ts.isExpressionStatement(node)&&ts.isCallExpression(node.expression)&&this.register(node.expression,unit))return;
  if(ts.isIfStatement(node)){const truth=this.truth(node.expression,unit);go(node.expression);if(truth!==false)go(node.thenStatement);if(truth!==true)go(node.elseStatement);return;}
  if(ts.isConditionalExpression(node)){const truth=this.truth(node.condition,unit);go(node.condition);if(truth!==false)go(node.whenTrue);if(truth!==true)go(node.whenFalse);return;}
  if(ts.isBinaryExpression(node)){
   const op=node.operatorToken.kind;
   if(op===K.AmpersandAmpersandToken){go(node.left);if(this.truth(node.left,unit)!==false)go(node.right);return;}
   if(op===K.QuestionQuestionToken||op===K.BarBarToken){
    go(node.left);
    if(op===K.BarBarToken&&this.truth(node.left,unit)===true)return;
    const left=this.value(node.left,unit);
    if(unit.kind==="test"||left.k==="absent"||left.k==="unknown")go(node.right);
    else if(left.k==="maybe"||left.k==="forward")go(node.right,{...unit,certain:false});
    return;
   }
  }
  if(ts.isCallExpression(node)||ts.isNewExpression(node)){this.call(node,unit,lazy);return;}
  if(ts.isBindingElement(node)&&ts.isObjectBindingPattern(node.parent)&&node.parent.parent.initializer&&this.fromTable(node.parent.parent.initializer,unit)){const name=(node.propertyName??node.name).text;if(name)this.accessed(name);}
  if(ts.isBindingElement(node)&&node.initializer){
   const found=unit.kind==="test"?absent:this.destructured(node,unit,0);
   if(found.k==="absent")go(node.initializer);else if(found.k==="maybe"||found.k==="forward"||found.k==="unknown")go(node.initializer,{...unit,certain:false});
   go(node.name);return;
  }
  if(ts.isTaggedTemplateExpression(node)&&this.value(node.tag,unit).k==="ext"&&node.tag.getText(unit.module.sf).endsWith("$")){
   const words=node.template.getText(unit.module.sf).slice(1,-1).trim().split(/\s+/);
   this.program(text(words[0]!),{k:"list",items:words.slice(1).map((w:string)=>w.includes("${")?unknown:text(w)),open:false},node,unit);
  }
  if(lazy){ts.forEachChild(node,(child:any)=>go(child));return;}
  if(ts.isPropertyAccessExpression(node)){
   if(node.name.text==="homedir"&&ts.isCallExpression(node.expression)){const callee=this.value(node.expression.expression,unit);if(callee.k==="ext"&&callee.name==="os.userInfo")this.builtin("os.userInfo.homedir",unit,node);}
   const base=this.value(node.expression,unit);
   if(base.k==="ns"&&/^(then|catch|finally)$/.test(node.name.text)){go(node.expression);return;}
   if(base.k==="ns"){this.use(this.repository.exported(base.module,node.name.text),unit,node);return;}
   if(base.k==="obj"){const found=base.p.get(node.name.text);if(found?.k==="fn"){this.use(found.target,unit,node);return;}if(found)return;}
   else if(base.k!=="ext"&&this.fromTable(node.expression,unit))this.accessed(node.name.text);
   go(node.expression);return;
  }
  if(ts.isObjectLiteralExpression(node)){this.object(node,unit);return;}
  if(ts.isIdentifier(node)){
   if(!isReference(node)||unit.replaced?.has(node.text))return;
   const declaration=lookup(node);
   if(!declaration)return;
   if(ts.isBindingElement(declaration)||ts.isVariableDeclaration(declaration)||ts.isParameter(declaration)){
    const held=this.value(node,unit),parent=node.parent;
    if(held.k==="fn"&&held.target.module!==unit.module){this.use(held.target,unit,node);return;}
    if(held.k==="ns"){if(!ts.isPropertyAccessExpression(parent)&&!ts.isVariableDeclaration(parent))this.use({namespace:held.module},unit,node);return;}
    if(!ts.isVariableDeclaration(declaration))return;
   }
   if(importOf(declaration)){this.use(this.repository.declared(unit.module,declaration),unit,node);return;}
   if(topLevel(declaration)&&unit.kind!=="test")this.use({module:unit.module,node:declaration},unit,node);
   return;
  }
  ts.forEachChild(node,(child:any)=>go(child));
 }
 /** 🧬️ A spread default port keeps only what nothing later replaces. */
 private object(node:any,unit:Unit):void{
  const properties=[...node.properties];
  properties.forEach((property:any,at:number)=>{
   if(!ts.isSpreadAssignment(property)){this.visit(property,unit,false);return;}
   const base=this.value(property.expression,unit);
   if(base.k!=="obj"){this.visit(property.expression,unit,false);return;}
   const replaced=new Set<string>();let open=false;
   for(const after of properties.slice(at+1)){
    if(!ts.isSpreadAssignment(after)){replaced.add(after.name.text??after.name.getText());continue;}
    const value=this.value(after.expression,unit);
    if(value.k==="obj"){for(const key of value.p.keys())replaced.add(key);open||=value.open;}else if(value.k!=="absent")open=true;
   }
   for(const [key,value] of base.p)if(value.k==="fn"&&!replaced.has(key))this.use(value.target,open?{...unit,certain:false}:unit,property);
  });
 }
 /** 🗃️ A call at module load that fills a table of the called module: what it hands over runs when the table is read. */
 private register(call:any,unit:Unit):boolean{
  const callee=this.value(call.expression,unit);
  if(callee.k!=="fn"||!callee.target.node.body)return false;
  const {module,node}=callee.target,tables:any[]=[];
  const search=(n:any):void=>{
   if(ts.isIdentifier(n)){const d=lookup(n);if(d&&ts.isVariableDeclaration(d)&&topLevel(d)&&d.initializer&&collection.test(d.initializer.getText(module.sf)))tables.push(d);}
   ts.forEachChild(n,search);
  };
  search(node.body);
  if(!tables.length)return false;
  if(this.record)this.record.shared=false;
  for(const table of tables){
   const rows=this.registries.get(table)??[];this.registries.set(table,rows);
   if(!rows.some(r=>r.nodes[0]===call.arguments[0]))rows.push({module:unit.module,nodes:[...call.arguments]});
   if(this.contexts.has(table))for(const item of call.arguments)this.entry(item,{...unit,kind:"body",certain:false,why:texts.table});
  }
  this.enter(callee.target,new Map(),{...unit,skip:new Set(tables)},unit.certain);
  return true;
 }
 /** 🔑️ Of a registered object only the members that reached code asks for run. */
 private entry(node:any,unit:Unit):void{
  const value=this.value(node,unit);
  if(value.k!=="obj"){this.visit(node,unit,false);return;}
  this.hold(value,unit);
 }
 private hold(value:Value&{k:"obj"},unit:Unit):void{
  for(const [name,member] of value.p){
   if(member.k==="obj"){this.hold(member,unit);continue;}
   if(member.k!=="fn")continue;
   if(this.members.has(name))this.use(member.target,unit,member.target.node);
   else{const rows=this.waiting.get(name)??[];this.waiting.set(name,rows);rows.push({node:member.target,unit});}
  }
 }
 private accessed(name:string):void{
  this.record?.effects.push({t:"member",name});
  if(this.members.has(name))return;
  this.members.add(name);
  const rows=this.waiting.get(name)??[];
  this.waiting.delete(name);
  const record=this.record;this.record=undefined;
  for(const row of rows)this.use(row.node,row.unit,row.node.node);
  this.record=record;
 }
 /** 🗄️ Whether a function hands out what a module-level collection holds, itself or through one it calls. */
 private readsTable(node:any,depth=0):boolean{
  const known=this.repository.tables.get(node);
  if(known!==undefined)return known;
  this.repository.tables.set(node,false);
  let found=false;
  const search=(n:any):void=>{
   if(found)return;
   if(ts.isIdentifier(n)&&isReference(n)){const d=lookup(n);if(d&&ts.isVariableDeclaration(d)&&topLevel(d)&&d.initializer&&collection.test(d.initializer.getText()))found=true;}
   else if(depth<2&&ts.isCallExpression(n)&&ts.isIdentifier(n.expression)){const d=lookup(n.expression);if(d&&ts.isFunctionDeclaration(d))found=this.readsTable(d,depth+1);}
   ts.forEachChild(n,search);
  };
  if(node.body)search(node.body);
  this.repository.tables.set(node,found);
  return found;
 }
 private fromTable(node:any,unit:Unit,depth=0):boolean{
  if(depth>6)return false;
  if(ts.isCallExpression(node)){const callee=this.value(node.expression,unit);return callee.k==="fn"&&ts.isFunctionLike(callee.target.node)&&this.readsTable(callee.target.node);}
  if(ts.isParenthesizedExpression(node)||ts.isNonNullExpression(node)||ts.isAwaitExpression(node)||ts.isAsExpression(node)||ts.isPropertyAccessExpression(node))return this.fromTable(node.expression,unit,depth+1);
  if(!ts.isIdentifier(node))return false;
  const declaration=lookup(node);
  return !!declaration&&ts.isVariableDeclaration(declaration)&&!!declaration.initializer&&this.fromTable(declaration.initializer,unit,depth+1);
 }
 private builtin(name:string,unit:Unit,node:any):void{
  const marker=this.markers.find(m=>m.module&&m.module+"."+m.name===name);
  if(marker)this.hit(marker,unit,`${this.repository.short(unit.module.path)}:${unit.module.sf.getLineAndCharacterOfPosition(node.getStart(unit.module.sf)).line+1} ${name}()`);
 }
 /** 🪢️ A name that is passed on or read counts as used. */
 private use(found:ReturnType<Repository["declared"]>,unit:Unit,node:any):void{
  if(!found){this.lose(unit,node,texts.unresolved);return;}
  if("external" in found||"data" in found)return;
  if("namespace" in found){for(const name of exportNames(found.namespace))this.use(this.repository.exported(found.namespace,name),{...unit,certain:false},node);return;}
  if(unit.skip?.has(found.node))return;
  const marker=this.marker(found);
  if(marker){this.hit(marker,unit,this.label(found.module,found.node));return;}
  if(this.spawner(found))return;
  const target=found.node;
  if(ts.isInterfaceDeclaration(target)||ts.isTypeAliasDeclaration(target))return;
  if(ts.isFunctionLike(target)){this.enter(found,new Map(),unit,unit.certain);return;}
  this.enter(found,new Map(),unit,unit.certain);
 }

 private call(node:any,unit:Unit,lazy:boolean):void{
  const args:any[]=[...node.arguments??[]],expression=node.expression;
  const rest=()=>{for(const argument of args)this.visit(argument,unit,lazy&&!ts.isFunctionLike(argument));};
  if(expression.kind===ts.SyntaxKind.ImportKeyword){const module=this.imported(node,unit);if(module){this.file(module,unit.chain,unit.certain,"init");if(escapes(node))for(const name of exportNames(module))this.use(this.repository.exported(module,name),{...unit,certain:false},node);}return;}
  const callee=this.value(expression,unit),written=expression.getText(unit.module.sf);
  if(ts.isIdentifier(expression)&&written==="require"&&!lookup(expression)){const module=this.imported(node,unit);if(module)for(const name of exportNames(module))this.use(this.repository.exported(module,name),{...unit,certain:false},node);return;}
  if(callee.k==="ext"){
   const name=callee.name;
   if(name==="os.homedir"||name==="os.default.homedir")this.builtin("os.homedir",unit,node);
   const spawn=/^child_process\.(default\.)?(spawn|spawnSync|execFile|execFileSync|fork)$/.exec(name);
   if(spawn){const first=this.value(args[0],unit);this.program(spawn[2]==="fork"?text("bun"):first,spawn[2]==="fork"?{k:"list",items:[first],open:true}:this.value(args[1],unit),node,unit);}
   else if(/^child_process\.(default\.)?(exec|execSync)$/.test(name))this.shell(this.value(args[0],unit),node,unit);
   else if(name==="Bun.spawn"||name==="Bun.spawnSync"){
    let list=this.value(args[0],unit);
    if(list.k==="obj")list=list.p.get("cmd")??unknown;
    if(list.k==="list")this.program(list.items[0]??unknown,{k:"list",items:list.items.slice(1),open:list.open},node,unit);else this.program(list,unknown,node,unit);
   }else if(name==="eval"||name==="Function")this.lose(unit,node,texts.evaluated);
   else if(name==="Worker"){const path=only(this.value(args[0],unit));if(path===undefined)this.lose(unit,node,texts.script);else this.script(path,node,unit);}
   else if(!ts.isIdentifier(expression))this.visit(expression,unit,lazy);
   rest();return;
  }
  if(ts.isIdentifier(expression)&&unit.replaced?.has(expression.text)){rest();return;}
  if(callee.k==="fn"){
   const loader=this.loaders.find(row=>nfc(row.file)===this.repository.short(callee.target.module.path)&&row.name===nameOf(callee.target.node));
   if(loader){this.product(loader,args,node,unit);rest();return;}
   const target=callee.target,marker=this.marker(target),spawner=this.spawner(target);
   if(marker){
    const state=this.replaced(marker,args,unit);
    if(state==="no")this.hit(marker,unit,this.label(target.module,target.node));
    else if(state==="maybe")this.hit({...marker,reason:texts.port},unit,this.label(target.module,target.node),false);
   }else if(spawner){
    const given=args.slice(spawner.args).map(a=>this.value(a,unit))[0]??absent;
    this.program(spawner.fixed?text(spawner.fixed):this.value(args[spawner.program],unit),given,node,unit);
   }else if(ts.isFunctionLike(target.node)){
    const env:Env=new Map(unit.module===target.module?unit.env:[]);
    let spread=false;
    target.node.parameters.forEach((parameter:any,at:number)=>{
     const argument=args[at];
     spread||=argument!==undefined&&ts.isSpreadElement(argument);
     let value:Value=spread?{k:"maybe"}:argument===undefined?absent:this.value(argument,unit);
     if(value.k==="unknown")value={k:"given"};else if(value.k==="forward")value={k:"maybe"};
     env.set(parameter,value);
    });
    this.enter(target,env,unit,unit.certain);
   }else if(ts.isClassLike(target.node))this.use(target,unit,node);
   if(ts.isPropertyAccessExpression(expression)){const base=this.value(expression.expression,unit);if(base.k!=="ns"&&base.k!=="obj")this.visit(expression.expression,unit,lazy);}
   else if(!ts.isIdentifier(expression))this.visit(expression,unit,lazy);
   rest();return;
  }
  if(callee.k!=="given"&&args.length>1){
   const program=only(this.value(args[0],unit)),list=this.value(args[1],unit),marker=program===undefined?undefined:this.programMarker(program);
   if(marker&&(list.k==="list"||ts.isArrayLiteralExpression(args[1]))&&!this.harmless(marker,list))this.hit({...marker,reason:texts.handed},unit,`${this.repository.short(unit.module.path)}:${unit.module.sf.getLineAndCharacterOfPosition(node.getStart(unit.module.sf)).line+1} ${written.slice(0,60)}(${program})`,false);
  }
  if(!lazy&&ts.isPropertyAccessExpression(expression)&&this.fromTable(expression.expression,unit))this.accessed(expression.name.text);
  this.visit(expression,unit,lazy);rest();
 }
 /** 🧬️ A harness that runs named functions of a product module against some replaced names. */
 private product(loader:Loader,args:any[],node:any,unit:Unit):void{
  const url=only(this.value(args[loader.module],unit)),names=this.value(args[loader.names],unit),ports=args[loader.ports]?this.value(args[loader.ports],unit):undefined;
  const path=url===undefined?undefined:url.startsWith("file:")?fileURLToPath(url):resolve(this.repository.root,url);
  const module=path?this.repository.load(path):null;
  if(!module||names.k!=="list"||names.open){this.lose(unit,node,texts.script);return;}
  const replaced=new Set(ports?.k==="obj"?ports.p.keys():[]),certain=unit.certain&&(!ports||ports.k==="obj"&&!ports.open);
  this.file(module,unit.chain,certain,"init");
  for(const name of names.items.map(only)){
   const local=name===undefined?undefined:declarations(module.sf).get(name);
   if(name!==undefined&&replaced.has(name))continue;
   if(!local){this.lose(unit,node,texts.unresolved);continue;}
   this.use(this.repository.declared(module,local),{...unit,module,certain,replaced},node);
  }
 }
 private replaced(marker:Marker,args:any[],unit:Unit):"yes"|"no"|"maybe"{
  if(!marker.unless)return "no";
  const argument=args[marker.unless.argument];
  let value:Value=argument?this.value(argument,unit):absent;
  if(marker.unless.key&&value.k!=="absent")value=value.k==="obj"?value.p.get(marker.unless.key)??(value.open?{k:"maybe"}:absent):{k:"maybe"};
  return value.k==="absent"?"no":value.k==="maybe"||value.k==="forward"||value.k==="unknown"?"maybe":"yes";
 }
 private programMarker(program:string):Marker|undefined{
  const name=program.split(/[\\/]/).at(-1)!.replace(/\.exe$/,"");
  return this.markers.find(m=>m.program===name);
 }
 private harmless(marker:Marker,args:Value):boolean{
  if(args.k!=="list")return false;
  const words=args.items.map(only);
  const verbs=words.filter((w):w is string=>w!==undefined&&!/^[-+]/.test(w));
  const first=words.find(w=>w===undefined||!/^\+/.test(w));
  if(first!==undefined&&marker.harmless?.includes(first))return true;
  return first!==undefined&&!first.startsWith("-")&&marker.harmless!==undefined&&(marker.harmless.includes(verbs[0]!)||marker.harmless.includes(verbs.slice(0,2).join(" ")));
 }
 private program(program:Value,args:Value,node:any,unit:Unit):void{
  if(program.k==="forward"||program.k==="maybe"){if(unit.kind==="body"&&program.k==="forward")return;this.lose(unit,node,texts.program);return;}
  if(program.k!=="str"){this.lose(unit,node,texts.program);return;}
  for(const value of program.s){
   const name=value.split(/[\\/]/).at(-1)!.replace(/\.exe$/,""),marker=this.programMarker(value);
   if(/^(powershell(\.exe)?|pwsh\.exe|cmd(\.exe)?|wmic|reg\.exe|taskkill|tasklist)$/.test(value.split(/[\\/]/).at(-1)!))continue;
   const at=`${this.repository.short(unit.module.path)}:${unit.module.sf.getLineAndCharacterOfPosition(node.getStart(unit.module.sf)).line+1} ${name}`;
   if(marker){if(!this.harmless(marker,args))this.hit(marker,unit,at);}
   else if(/^(bun|node|tsx)$/.test(name))this.runtime(args,node,unit);
   else if(/^(sh|bash|zsh|cmd|pwsh|powershell)$/.test(name)){const items=args.k==="list"?args.items.map(only):[];const flag=items.findIndex(w=>w==="-c"||w==="-lc");if(flag>=0&&items[flag+1]!==undefined)this.shell(text(items[flag+1]!),node,unit);else this.lose(unit,node,texts.script);}
   else if(/^(python3?|repo|npx|bunx|nx|make|env|xargs|sudo|nice|timeout)$/.test(name))this.lose(unit,node,texts.script);
   else if(scriptFile.test(value))this.script(value,node,unit);
  }
 }
 private runtime(args:Value,node:any,unit:Unit):void{
  if(args.k!=="list"){this.lose(unit,node,texts.script);return;}
  for(let at=0;at<args.items.length;at++){
   const word=only(args.items[at]!);
   if(word===undefined){this.lose(unit,node,texts.script);return;}
   if(word==="-e"||word==="--eval"){
    const code=only(args.items[at+1]??unknown);
    if(code===undefined){this.lose(unit,node,texts.evaluated);return;}
    const module=this.repository.load(join(dirname(unit.module.path),`«eval ${this.id(node)}».ts`),code);
    if(module)this.file(module,unit.chain,unit.certain,"test");else this.lose(unit,node,texts.parse);
    return;
   }
   if(word.startsWith("-")||word==="test"||word==="run")continue;
   this.script(word,node,unit);return;
  }
  if(args.open||args.items.length&&!args.items.every(i=>only(i)?.startsWith("-")))this.lose(unit,node,texts.script);
 }
 private script(value:string,node:any,unit:Unit):void{
  const path=this.repository.path(value.startsWith("file:")?value:resolve(dirname(unit.module.path),value),unit.module.path)??this.repository.file(resolve(this.repository.root,value));
  const module=path&&scriptFile.test(path)?this.repository.load(path):null;
  if(module)this.file(module,unit.chain,unit.certain,"test");else this.lose(unit,node,texts.script);
 }
 private shell(command:Value,node:any,unit:Unit):void{
  const line=only(command);
  if(line===undefined){this.lose(unit,node,texts.program);return;}
  for(const part of line.split(/&&|\|\|?|;|\n/)){
   const [head,...tail]=part.trim().split(/\s+/);
   if(head)this.program(text(head),{k:"list",items:tail.map(w=>w.includes("$")?unknown:text(w.replace(/^["']|["']$/g,""))),open:false},node,unit);
  }
 }
}

/** 🔣️ A JSON document as a value, so that a program named by a schema is read. */
function dataValue(data:unknown,depth:number):Value{
 if(typeof data==="string")return text(data);
 if(depth>6||data===null||typeof data!=="object")return unknown;
 if(Array.isArray(data))return {k:"list",items:data.slice(0,32).map(item=>dataValue(item,depth+1)),open:data.length>32};
 return {k:"obj",p:new Map(Object.entries(data).slice(0,64).map(([key,item])=>[key,dataValue(item,depth+1)])),open:true};
}

/** 🎈️ Whether a freshly imported namespace leaves the sight of the tool as a whole. */
function escapes(call:any):boolean{
 let at=call.parent;
 while(ts.isAwaitExpression(at)||ts.isParenthesizedExpression(at))at=at.parent;
 if(ts.isArrayLiteralExpression(at)&&ts.isCallExpression(at.parent)&&at.parent.expression.getText()==="Promise.all"){
  let all=at.parent.parent;
  while(ts.isAwaitExpression(all))all=all.parent;
  if(ts.isVariableDeclaration(all)&&ts.isArrayBindingPattern(all.name))return false;
 }
 if(ts.isVariableDeclaration(at)||ts.isExpressionStatement(at))return false;
 if(!ts.isPropertyAccessExpression(at))return true;
 const then=at.parent;
 return at.name.text==="then"&&ts.isCallExpression(then)&&!!then.arguments[0]&&!ts.isFunctionLike(then.arguments[0]);
}

function exportNames(module:Module):string[]{
 const names:string[]=[];
 for(const statement of module.sf.statements){
  if(ts.isExportDeclaration(statement)){const clause=statement.exportClause;if(clause?.elements&&!statement.isTypeOnly)for(const e of clause.elements)if(!e.isTypeOnly)names.push(e.name.text);continue;}
  if(!(ts.canHaveModifiers(statement)&&ts.getModifiers(statement)?.some((m:any)=>m.kind===ts.SyntaxKind.ExportKeyword)))continue;
  if(ts.isInterfaceDeclaration(statement)||ts.isTypeAliasDeclaration(statement))continue;
  if(ts.isVariableStatement(statement)){for(const d of statement.declarationList.declarations)if(ts.isIdentifier(d.name))names.push(d.name.text);}
  else if(statement.name)names.push(statement.name.text);
 }
 return names;
}

/** 🧾️ The answer for one test file. */
export type ReachResultV1=Readonly<{file:string;verdict:"reaches"|"clear"|"cannot";hits:Hit[];lost:{chain:string[];why:Text}[]}>;

/** 🧭️ Answers each file over one shared parse cache. */
export function reachV1(files:readonly string[],options:Readonly<{root?:string;markers?:string;each?:(result:ReachResultV1)=>void}>={}):ReachResultV1[]{
 const repository=new Repository(options.root??home),table=JSON.parse(readFileSync(options.markers??join(here,"reach.json"),"utf8"));
 return files.map(file=>{
  const trace=new Trace(repository,table),path=resolve(file),done=(result:ReachResultV1)=>(options.each?.(result),result);
  if(!scriptFile.test(path))return done({file:repository.short(path),verdict:"cannot",hits:[],lost:[{chain:[repository.short(path)],why:texts.language}]});
  trace.run(path);
  const hits=trace.hits.filter(h=>h.certain||!trace.hits.some(o=>o.kind===h.kind&&o.certain));
  return done({file:repository.short(path),verdict:hits.some(h=>h.certain)?"reaches":hits.length||trace.lost.length?"cannot":"clear",hits,lost:trace.lost});
 });
}

/** 📜️ The test files a run script starts, read with the words of `check-banned.py`. */
export function scriptTestsV1(script:string,root:string=home):{files:string[];unread:string[]}{
 const code=[
  "import importlib.util,json,os,subprocess,sys",
  "spec=importlib.util.spec_from_file_location('banned',sys.argv[1]);m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)",
  "m.R=sys.argv[2]+'/';files=m.repo_files();tests=[p for p in files if m.re.search(r'(\\.test\\.[cm]?[jt]sx?$|🧪️tests/.*\\.([cm]?[jt]sx?|rs|py)$)',p)]",
  "text=open(sys.argv[3],encoding='utf8').read()",
  "found,unread=m.hits(text,tests,m.suites(files))",
  "named=[w for w in m.words(text) if m.re.search(r'(\\.test\\.[cm]?[jt]sx?|🧪️tests/.*\\.[cm]?[jt]sx?)$',w) and os.path.isfile(os.path.join(m.R,w))]",
  "print(json.dumps({'files':sorted(set([p for p,_ in found]+named)),'unread':unread}))",
 ].join("\n");
 const out=JSON.parse(execFileSync(process.platform==="win32"?"python":"python3",["-I","-c",code,join(here,"check-banned.py"),root,resolve(script)],{encoding:"utf8",maxBuffer:1<<26}));
 return {files:out.files.map((f:string)=>resolve(root,f)),unread:out.unread};
}

function main(argv:readonly string[]):number{
 let json=false,root=home,markers:string|undefined,languages:Language[]=["en","de"];
 const inputs:string[]=[];
 for(const word of argv){
  if(word==="--json")json=true;
  else if(word==="--lang=en"||word==="--lang=de")languages=[word.slice(7) as Language];
  else if(word.startsWith("--root="))root=resolve(word.slice(7));
  else if(word.startsWith("--markers="))markers=resolve(word.slice(10));
  else if(word.startsWith("--")){inputs.length=0;break;}
  else inputs.push(word);
 }
 if(!inputs.length){console.error("usage: node reach.ts [--json] [--lang=en|de] [--root=<folder>] [--markers=<file>] <test file or run script>...");return 3;}
 const say=(row:Text)=>languages.map(l=>row[l]).join(" / "),files:string[]=[],extra:ReachResultV1[]=[];
 for(const input of inputs){
  if(scriptFile.test(input)){files.push(resolve(input));continue;}
  const read=scriptTestsV1(input,root);
  files.push(...read.files);
  const lost=read.unread.map(word=>({chain:[input,word],why:texts.word}));
  if(!read.files.length&&!lost.length)lost.push({chain:[input],why:texts.none});
  if(lost.length)extra.push({file:input,verdict:"cannot",hits:[],lost});
 }
 const show=(result:ReachResultV1):void=>{
  if(json)return;
  console.log(`${say(texts[result.verdict])}  ${result.file}`);
  for(const hit of result.hits)console.log(`  [${hit.kind}${hit.certain?"":" ?"}] ${say(hit.reason)}\n    ${hit.chain.join("\n    → ")}`);
  if(result.verdict==="cannot")for(const lost of result.lost.slice(0,5))console.log(`  [?] ${say(lost.why)}\n    ${lost.chain.join("\n    → ")}`);
 };
 extra.forEach(show);
 const results=[...reachV1([...new Set(files)],{root,markers,each:show}),...extra];
 const count=(verdict:string)=>results.filter(r=>r.verdict===verdict).length;
 if(json)console.log(JSON.stringify(results,null,1));
 else console.log(`${results.length} ${say(texts.summary)}: ${say(texts.reaches)} ${count("reaches")}, ${say(texts.cannot)} ${count("cannot")}, ${say(texts.clear)} ${count("clear")}`);
 return count("reaches")?1:count("cannot")?2:0;
}

if(process.argv[1]&&resolve(process.argv[1])===fileURLToPath(import.meta.url))process.exit(main(process.argv.slice(2)));
