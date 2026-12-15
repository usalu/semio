import {expect,test} from "bun:test";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import ts from "typescript";
import {PORT_COMPILERS_V1,extractPortedFunctionSyncV1,extractPortedFunctionV1,extractPortedFunctionsSyncV1,extractPortedFunctionsV1,planPortExtractionV1} from "../🟦️.ts";
import {PORT_EXTRACTION_TEXTS_V1,portExtractionTextV1} from "../📖️texts/🟦️.ts";
import {placeholdersV1} from "../../../🏗️build/🗣️language/📖️catalog/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import texts from "../📖️texts/🔣️.json" with {type:"json"};
import corpus from "./🧫️fixtures/🔣️.json" with {type:"json"};

type Vector=(typeof corpus.cases)[number];
const product=new URL("./🧫️fixtures/🧱️product/🟦️.ts",import.meta.url),stateful=new URL("./🧫️fixtures/🧱️product/🔁️state.ts",import.meta.url),real=await import(product.href) as {describeV1(name:string):string;twiceV1(name:string):number;lateV1(name:string):Promise<number>};
const refusal=(body:()=>unknown):any=>{try{body();}catch(error){return error;}throw Error("no refusal");};
const refusalAsync=async(body:()=>Promise<unknown>):Promise<any>=>{try{await body();}catch(error){return error;}throw Error("no refusal");};
const plans=corpus.cases.filter((row):row is Vector&{plan:NonNullable<Vector["plan"]>}=>"plan" in row&&row.plan!==undefined),refusals=corpus.cases.filter((row):row is Vector&{refusal:NonNullable<Vector["refusal"]>}=>"refusal" in row&&row.refusal!==undefined);

/** Independent oracle: the TypeScript checker binds every identifier; a value reference is free when its symbol is declared outside the function. */
function checkerFree(source:string,name:string):string[]{
 const file="vector.ts",sourceFile=ts.createSourceFile(file,source,ts.ScriptTarget.Latest,true,ts.ScriptKind.TS),options:ts.CompilerOptions={target:ts.ScriptTarget.ES2022,noResolve:true,types:[],noEmit:true},host=ts.createCompilerHost(options),original=host.getSourceFile.bind(host);
 host.getSourceFile=(fileName,...rest)=>fileName===file?sourceFile:original(fileName,...rest);
 const checker=ts.createProgram([file],options,host).getTypeChecker(),target=sourceFile.statements.find(row=>(ts.isFunctionDeclaration(row)&&row.name?.text===name)||(ts.isVariableStatement(row)&&row.declarationList.declarations.some(item=>ts.isIdentifier(item.name)&&item.name.text===name)))!,out=new Set<string>(),own=(node:ts.Node)=>node===target||(ts.isVariableDeclaration(node)&&node.parent.parent===target),inside=(node:ts.Node)=>node.pos>=target.pos&&node.end<=target.end&&!own(node),declared=ts.isFunctionDeclaration(target)?target.name:(target as ts.VariableStatement).declarationList.declarations.find(item=>ts.isIdentifier(item.name)&&item.name.text===name)?.name,valueFlags=ts.SymbolFlags.Variable|ts.SymbolFlags.Function|ts.SymbolFlags.Class|ts.SymbolFlags.RegularEnum|ts.SymbolFlags.ConstEnum|ts.SymbolFlags.ValueModule|ts.SymbolFlags.Alias;
 const visit=(node:ts.Node):void=>{
  if(ts.isIdentifier(node)&&node!==declared&&!ts.findAncestor(node,ancestor=>ts.isTypeNode(ancestor)&&!(ts.isExpressionWithTypeArguments(ancestor)&&ts.isHeritageClause(ancestor.parent)&&ancestor.parent.token===ts.SyntaxKind.ExtendsKeyword&&ts.isClassLike(ancestor.parent.parent)))){
   const parent=node.parent,symbol=ts.isShorthandPropertyAssignment(parent)&&parent.name===node?checker.getShorthandAssignmentValueSymbol(parent):checker.getSymbolAtLocation(node);
   if(symbol&&symbol.flags&valueFlags&&!(symbol.flags&ts.SymbolFlags.Property)&&!(symbol.declarations??[]).some(inside))out.add(node.text);
  }
  ts.forEachChild(node,visit);
 };
 visit(target);
 return [...out].sort();
}

test("the corpus is a valid corpus of its own schema (Ajv)",()=>{
 expect(new Ajv({strict:false}).validate(schema,corpus)).toBe(true);
});

test("every plan vector derives the expected free identifiers, imports, copied declarations, globals and overrides",()=>{
 for(const row of plans){
  const plan=planPortExtractionV1({source:row.source.join("\n"),name:row.name,ports:row.ports});
  expect({id:row.id,plan:{...plan,imports:plan.imports.map(({local,specifier,imported})=>({local,specifier,imported}))}}).toEqual({id:row.id,plan:row.plan});
 }
});

test("the free identifiers of every plan vector equal the independent TypeScript checker",()=>{
 for(const row of plans)expect({id:row.id,free:[...planPortExtractionV1({source:row.source.join("\n"),name:row.name,ports:row.ports}).free].sort()}).toEqual({id:row.id,free:checkerFree(row.source.join("\n"),row.name)});
});

test("every refusal vector refuses with the typed key, code and the identifier and module it names",()=>{
 for(const row of refusals){
  const error=refusal(()=>planPortExtractionV1({source:row.source.join("\n"),name:row.name,ports:row.ports,label:"fixture-module.ts"}));
  expect({id:row.id,name:error.name,key:error.key,code:error.code}).toEqual({id:row.id,name:"RepoError",key:row.refusal.key,code:row.refusal.code});
  expect(error.values.module).toBe("fixture-module.ts");
  expect(error.values.identifier??error.values.name).toBe(row.refusal.identifier);
 }
});

test("by default every import, helper, global and import.meta is bound to the real implementation",async()=>{
 const extracted=await extractPortedFunctionV1<typeof real.describeV1>({module:product,name:"describeV1"}),twice=await extractPortedFunctionV1<typeof real.twiceV1>({module:product,name:"twiceV1"});
 for(const name of ["x","longer-name",""]){expect(extracted(name)).toBe(real.describeV1(name));expect(twice(name)).toBe(real.twiceV1(name));}
});

test("only the deliberately faked port is replaced and the rest stays real",async()=>{
 const fake=await extractPortedFunctionV1<typeof real.describeV1>({module:product,name:"describeV1",ports:{measure:()=>99}});
 expect(fake("x")).toBe(real.describeV1("x").replace("|1|","|99|"));
 const cut=await extractPortedFunctionV1<typeof real.describeV1>({module:product,name:"describeV1",ports:{label:(name:string)=>"fake:"+name}});
 expect(cut("x")).toBe(real.describeV1("x").replace("product:a/x","fake:x"));
});

test("every independent compiler yields the same function as the real module",async()=>{
 for(const compiler of PORT_COMPILERS_V1){
  const extracted=await extractPortedFunctionV1<typeof real.describeV1>({module:product,name:"describeV1",compiler});
  expect({compiler,value:extracted("x")}).toEqual({compiler,value:real.describeV1("x")});
 }
});

test("several functions extracted together share one scope, a top-level await and a port that cuts a multi-declarator statement",async()=>{
 const both=await extractPortedFunctionsV1<{bumpV1():number;readV1():number}>({module:stateful,names:["bumpV1","readV1"]});
 expect(both.readV1()).toBe(3);expect(both.bumpV1()).toBe(1);expect(both.readV1()).toBe(4);
 const apart=await extractPortedFunctionV1<()=>number>({module:stateful,name:"readV1",ports:{limit:10}});
 expect(apart()).toBe(10);
 const measured=await extractPortedFunctionV1<(name:string)=>number>({module:stateful,name:"measuredV1",ports:{measure:()=>2}});
 expect(measured("x")).toBe(5);
});

test("a shared bag binds only what the function uses while the strict ports stay all-used",async()=>{
 const shared={measure:()=>5,clock:{now:()=>1},ghost:1},fake=await extractPortedFunctionV1<typeof real.twiceV1>({module:product,name:"twiceV1",shared});
 expect(fake("x")).toBe(10);
 const strict=await refusalAsync(()=>extractPortedFunctionV1({module:product,name:"twiceV1",ports:shared}));
 expect(strict.key).toBe("port-extraction.port.unused");
 expect(strict.values.identifier).toBe("clock, ghost");
});

test("a relative dynamic import resolves against the module and a patched source replaces the text read",async()=>{
 const late=await extractPortedFunctionV1<typeof real.lateV1>({module:product,name:"lateV1"});
 expect(await late("abc")).toBe(await real.lateV1("abc"));
 const patched=await extractPortedFunctionV1<typeof real.describeV1>({module:product,name:"describeV1",source:readFileSync(product,"utf8").replace("product:","patched:")});
 expect(patched("x")).toBe(real.describeV1("x").replace("product:","patched:"));
});

test("a port the function does not use refuses with the identifier and the module",async()=>{
 const error=await refusalAsync(()=>extractPortedFunctionV1({module:product,name:"twiceV1",ports:{clock:{}}}));
 expect(error.key).toBe("port-extraction.port.unused");
 expect(error.values.identifier).toBe("clock");
 expect(error.values.module).toBe(fileURLToPath(product));
});

test("an unreadable module and a missing function refuse with the module",async()=>{
 const missing=await refusalAsync(()=>extractPortedFunctionV1({module:product,name:"absentV1"})),unreadable=await refusalAsync(()=>extractPortedFunctionV1({module:product.pathname+".absent",name:"x"}));
 expect(missing.key).toBe("port-extraction.target.missing");
 expect(unreadable.key).toBe("port-extraction.source.unreadable");
});

test("every refusal renders in English and German with exactly its placeholders",()=>{
 for(const key of Object.keys(texts.messages) as (keyof typeof texts.messages)[]){
  const values=Object.fromEntries(placeholdersV1(texts.messages[key].en).map(name=>[name,"v"]));
  expect(portExtractionTextV1("en",key,values).length).toBeGreaterThan(0);
  expect(portExtractionTextV1("de",key,values).length).toBeGreaterThan(0);
  expect([...placeholdersV1(texts.messages[key].de)].sort()).toEqual([...placeholdersV1(texts.messages[key].en)].sort());
 }
 expect(PORT_EXTRACTION_TEXTS_V1.id).toBe("port-extraction");
});

test("the synchronous extraction binds the same real imports, helpers and ports as the asynchronous one for every compiler",async()=>{
 for(const compiler of PORT_COMPILERS_V1){
  const extracted=extractPortedFunctionSyncV1<typeof real.describeV1>({module:product,name:"describeV1",compiler});
  expect({compiler,value:extracted("x")}).toEqual({compiler,value:real.describeV1("x")});
 }
 const fake=extractPortedFunctionSyncV1<typeof real.describeV1>({module:product.href,name:"describeV1",ports:{measure:()=>99}});
 expect(fake("x")).toBe(real.describeV1("x").replace("|1|","|99|"));
 expect(fake("x")).toBe((await extractPortedFunctionV1<typeof real.describeV1>({module:product,name:"describeV1",ports:{measure:()=>99}}))("x"));
});

test("synchronous extraction shares one scope, refuses by name and refuses a top-level await",()=>{
 const both=extractPortedFunctionsSyncV1<{bumpV1():number;readV1():number}>({module:stateful,source:readFileSync(stateful,"utf8").replace("await Promise.resolve(3)","3"),names:["bumpV1","readV1"]});
 expect(both.readV1()).toBe(3);
 expect(both.bumpV1()).toBe(1);
 expect(both.readV1()).toBe(4);
 expect(refusal(()=>extractPortedFunctionSyncV1({module:product,name:"twiceV1",ports:{clock:{}}})).key).toBe("port-extraction.port.unused");
 expect(refusal(()=>extractPortedFunctionSyncV1({module:product,name:"absentV1"})).key).toBe("port-extraction.target.missing");
 expect(refusal(()=>extractPortedFunctionSyncV1({module:product,name:"describeV1",compiler:code=>Promise.resolve(code) as unknown as string})).key).toBe("port-extraction.compiler.asynchronous");
 expect(refusal(()=>extractPortedFunctionSyncV1({module:stateful,name:"readV1"})).key).toBe("port-extraction.extraction.asynchronous");
});

test("a port that cuts only some names of a destructuring declaration keeps its siblings real",async()=>{
 const pattern=new URL("./🧫️fixtures/🧱️product/🧩️pattern.ts",import.meta.url);
 expect((await extractPortedFunctionV1<()=>number>({module:pattern,name:"patternV1"}))()).toBe(1225);
 expect((await extractPortedFunctionV1<()=>number>({module:pattern,name:"patternV1",ports:{alpha:7}}))()).toBe(7225);
 expect((await extractPortedFunctionV1<()=>number>({module:pattern,name:"patternV1",ports:{first:9,renamed:1}}))()).toBe(1921);
 expect(extractPortedFunctionSyncV1<()=>number>({module:pattern,name:"patternV1",ports:{rest:[]}})()).toBe(1205);
});
