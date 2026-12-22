import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {existsSync,readFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import ts from "typescript";
import {fileURLToPath} from "node:url";
import fixture from "./🎮️cut-route.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {rootDevPlaygroundRequestV1} from "../📨️playground-request/🟦️.ts";

test("only the declared browser prototype requests select a source cut",()=>{
 const valid=new Ajv().compile({type:"object",required:["version","cases"],properties:{version:{const:1},cases:{type:"array",items:{type:"object",required:["argv","cut"],properties:{argv:{type:"array",items:{type:"string"}},cut:{enum:[true,false,null]},component:{enum:["gis","norm"]},request:{type:"object"}},additionalProperties:false}}},additionalProperties:false});
 expect(valid(fixture)).toBe(true);
 const admit=new Ajv({strict:false}).compile(schema.$defs.PlaygroundRequest);
 for(const row of fixture.cases){
  if("request" in row)expect(admit(row.request),row.argv.join(" ")).toBe(row.cut===true);
  const request=rootDevPlaygroundRequestV1(row.argv);
  expect(request?request.sourceCut===true:null,row.argv.join(" ")).toBe(row.cut);
  expect(request?.sourceCutComponent).toBe(row.component);
 }
});

test("dispatch uses the received cut only for the overlay child",()=>{
 const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("dev.ts",source,ts.ScriptTarget.Latest,true);
 let branch:import("typescript").IfStatement|undefined;
 const visit=(node:import("typescript").Node)=>{if(ts.isIfStatement(node)&&node.expression.getText(tree)==="request.sourceCut")branch=node;ts.forEachChild(node,visit);};visit(tree);
 expect(branch).toBeDefined();const text=branch!.getText(tree);
 expect(text.indexOf("withPreparedPlaygroundCutChildV1(")).toBeGreaterThan(-1);
 expect(text).toContain("resolve(this.implementationRoot) === resolve(workspace)");
 expect(text.indexOf("rootReceivedPlaygroundV1(")).toBeGreaterThan(text.indexOf("withPreparedPlaygroundCutChildV1("));
 expect(text.indexOf("received.root !== resolve(this.implementationRoot)")).toBeGreaterThan(text.indexOf("rootReceivedPlaygroundV1("));
 expect(text.indexOf("runWithReceivedPlaygroundV1(")).toBeGreaterThan(text.indexOf("received.root !== resolve(this.implementationRoot)"));
 const db=new Database(":memory:");try{for(const row of [{cut:0,same:1,route:"live"},{cut:1,same:1,route:"parent"},{cut:1,same:0,route:"receiver"}])expect((db.query("select case when ?1=0 then 'live' when ?2=1 then 'parent' else 'receiver' end route").get(row.cut,row.same) as {route:string}).route).toBe(row.route);}finally{db.close();}
});

test("the root gate and received wrapper use the same declared option predicate",()=>{
 const root=readFileSync("📜️script.ts","utf8"),tree=ts.createSourceFile("root.ts",root,ts.ScriptTarget.Latest,true),calls:string[]=[],received:string[]=[],dispatched:string[]=[];
 const visit=(node:import("typescript").Node)=>{
  if(ts.isCallExpression(node)){
   const name=node.expression.getText(tree);
   if(name==="sourceCutOptionV1")calls.push(node.arguments[0]!.getText(tree));
   if(name==="withRootReceivedPlaygroundV1")received.push(node.arguments[1]!.getText(tree));
   if(name==="runWorkspaceScriptMain"&&ts.isObjectLiteralExpression(node.arguments[1]!)){const argv=node.arguments[1].properties.find(p=>ts.isPropertyAssignment(p)&&p.name.getText(tree)==="argv");if(argv&&ts.isPropertyAssignment(argv))dispatched.push(argv.initializer.getText(tree));}
  }
  ts.forEachChild(node,visit);
 };visit(tree);
 expect(calls).toEqual(["segments.at(-1)","selected.at(-1)"]);
 expect(received).toEqual(["selected"]);
 expect(dispatched).toEqual(["args","args","[...selected]"]);
});

test("both live WGPU paths forward the original request to source admission",()=>{
 const source=readFileSync(new URL("../../🎮️playground/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("playground.ts",source,ts.ScriptTarget.Latest,true);
 const calls:Record<string,string[]>={ensureWgpuRenderer:[],serveWgpuPlayground:[],ensureRunSourceWgpuRendererV1:[]};
 const visit=(node:import("typescript").Node)=>{
  if(ts.isCallExpression(node)){
   const values=calls[node.expression.getText(tree)];
   if(Array.isArray(values))values.push(node.arguments[node.expression.getText(tree)==="ensureRunSourceWgpuRendererV1"?3:2]?.getText(tree)??"");
  }
  ts.forEachChild(node,visit);
 };visit(tree);
 expect(calls).toEqual({ensureWgpuRenderer:["argv","argv"],serveWgpuPlayground:["argv"],ensureRunSourceWgpuRendererV1:["argv"]});
});

test("the request admission reaches no playground owner module that a provider closure could not import",()=>{
 const seen=new Set<string>(),pending=[fileURLToPath(new URL("../📨️playground-request/🟦️.ts",import.meta.url))];
 while(pending.length){
  const path=pending.pop()!;if(seen.has(path))continue;seen.add(path);
  const tree=ts.createSourceFile(path,readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true);
  const visit=(node:import("typescript").Node)=>{
   const specifier=(ts.isImportDeclaration(node)||ts.isExportDeclaration(node))&&node.moduleSpecifier&&ts.isStringLiteral(node.moduleSpecifier)?node.moduleSpecifier.text:ts.isCallExpression(node)&&node.expression.kind===ts.SyntaxKind.ImportKeyword&&ts.isStringLiteral(node.arguments[0]!)?(node.arguments[0] as import("typescript").StringLiteral).text:undefined;
   if(specifier?.startsWith(".")&&specifier.endsWith(".ts")){const target=resolve(dirname(path),specifier);if(existsSync(target))pending.push(target);}
   ts.forEachChild(node,visit);
  };visit(tree);
 }
 const owner=join("🛠️dev","🎮️playground"),registry=join("🔌️plugin","📇️registry");
 expect([...seen].filter(path=>path.includes(owner)||path.includes(registry)||path.includes("🛂️manifest")||path.includes("🤖️generated"))).toEqual([]);
});
