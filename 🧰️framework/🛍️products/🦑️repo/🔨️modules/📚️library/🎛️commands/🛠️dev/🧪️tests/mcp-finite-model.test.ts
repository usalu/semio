import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import ts from "typescript";
import cases from "./mcp-finite-model.json";
import {runFiniteMcpModelV1} from "../mcp-finite-model.ts";
import {McpCatalogStaleV1} from "../../../../../../💻️os/🔨️modules/🌉️mcp/📡️stdio/📦️component-models/⏳️catalog-stage/🟦️.ts";

test("finite model requires the selected catalog and checked publication",async()=>{
 using db=new Database(":memory:");
 for(const row of cases.cases){
  const events:string[]=[],signal=new AbortController().signal;
  const ok=await runFiniteMcpModelV1("note",signal,{catalog:async()=>{events.push("catalog");if(!row.catalog)throw Error("catalog");},select:async()=>{events.push("select");if(!row.selected)throw Error("selected");return {pluginId:"note",cratePath:"note",packageId:"id",packageName:"package",role:"plugin"};},build:async()=>{events.push("build");},verify:async()=>{events.push("verify");if(!row.published)throw Error("publication");}}).then(()=>true,()=>false);
  const oracle=db.query("select ?1 and ?2 and ?3 as ok").get(+row.catalog,+row.selected,+row.published) as {ok:number};
  expect(ok,row.id).toBe(row.ok);expect(ok).toBe(Boolean(oracle.ok));expect(events[0]).toBe("catalog");if(ok)expect(events).toEqual(["catalog","select","build","verify"]);
 }
});

test("finite model recovers one stale catalog without rebuilding or changing publisher",async()=>{
 using db=new Database(":memory:");expect(new Ajv({strict:true}).validate(cases.recoverySchema,cases.recovery)).toBe(true);
 for(const row of cases.recovery){const events:string[]=[],initial={pluginId:"note",cratePath:"note",packageId:"id",packageName:"package",role:"plugin"},fresh={...initial,...row.changed?{[row.changed]:"changed"}:{}},controller=new AbortController();let selections=0,verifications=0;
  const ok=await runFiniteMcpModelV1("note",controller.signal,{catalog:async()=>{events.push("catalog");},select:async()=>{events.push("select");return ++selections===1?initial:fresh;},build:async()=>{events.push("build");},verify:async()=>{events.push("verify");if(++verifications===1)throw row.failure==="stale"?new McpCatalogStaleV1():Error("other");if(row.secondStale)throw new McpCatalogStaleV1();}}).then(()=>true,()=>false);
  const oracle=db.query("select ?1 = 1 and ?2 = 0 and ?3 = 0 as ok").get(+(row.failure==="stale"),+(row.changed!==""),+row.secondStale) as {ok:number};expect(ok,row.id).toBe(row.ok);expect(ok,row.id).toBe(Boolean(oracle.ok));expect(events.filter(value=>value==="build")).toHaveLength(1);expect(events.filter(value=>value==="catalog").length).toBe(row.failure==="stale"?2:1);expect(events.filter(value=>value==="verify").length).toBe(row.failure==="stale"&&!row.changed?2:1);
 }
});

test("finite stale recovery respects cancellation during catalog refresh",async()=>{
 const controller=new AbortController(),events:string[]=[],selection={pluginId:"note",cratePath:"note",packageId:"id",packageName:"package",role:"plugin"};let catalogs=0;
 await expect(runFiniteMcpModelV1("note",controller.signal,{catalog:async()=>{events.push("catalog");if(++catalogs===2)controller.abort();},select:async()=>{events.push("select");return selection;},build:async()=>{events.push("build");},verify:async()=>{events.push("verify");throw new McpCatalogStaleV1();}})).rejects.toThrow();
 expect(events).toEqual(["catalog","select","build","verify","catalog"]);
});

test("the finite producer resolves its real owner modules",async()=>{
 const file=new URL("../mcp-finite-model.ts",import.meta.url),ast=ts.createSourceFile(file.pathname,readFileSync(file,"utf8"),ts.ScriptTarget.Latest,true),paths:string[]=[];
 const visit=(node:ts.Node):void=>{if(ts.isCallExpression(node)&&node.expression.kind===ts.SyntaxKind.ImportKeyword&&node.arguments.length===1&&ts.isStringLiteral(node.arguments[0]!))paths.push(node.arguments[0]!.text);ts.forEachChild(node,visit);};visit(ast);
 const names=["rootDevMcpModelConfigurationV1","createMcpNativePreparationV1","runPlaygroundStageV1","stageLiveMcpModelV1","tryStageMcpCatalogV1","findPlaygroundCatalogProviderV1","playgroundCatalogCurrentV1","withMcpBuildCapacityV1","inspectMcpPublisherV1","readNativeCatalogV1","withComponentModelV1","readPhysicalFileV1","withExistingCheckoutSnapshotV1"];
 expect(paths.length).toBe(names.length);for(const [index,path] of paths.entries())expect(typeof (await import(new URL(path,file).href))[names[index]!]).toBe("function");
});

test("the finite route keeps issuer, model and publisher checks",()=>{
 const text=readFileSync(new URL("../mcp-finite-model.ts",import.meta.url),"utf8");
 for(const owner of ["rootDevMcpModelConfigurationV1(workspace)","preparation.withPrerequisite(signal", "preparation.prepareCompiler(signal)","tryStageMcpCatalogV1(","stageLiveMcpModelV1(","withComponentModelV1("])expect(text).toContain(owner);
 expect(text.match(/inspectMcpPublisherV1\(workspace,catalog,selection,signal,selection\)/gu)).toHaveLength(2);
 expect(text).toContain("withExistingCheckoutSnapshotV1(workspace,root,signal");
 expect(text).toContain("snapshot.digest!==sourceDigest");
 expect(text).toContain("{root:snapshot.root,sha256:snapshot.digest}");
 expect(text).not.toContain("servePublishedMcpStdioV1");
});

test("finite model refuses a changed identity and preserves cancellation",async()=>{
 const events:string[]=[],controller=new AbortController();
 const ports={catalog:async()=>{events.push("catalog");},select:async()=>({pluginId:"other",cratePath:"note",packageId:"id",packageName:"package",role:"plugin"}),build:async()=>{events.push("build");},verify:async()=>{events.push("verify");}};
 await expect(runFiniteMcpModelV1("note",controller.signal,ports)).rejects.toThrow("Exact selected MCP model required");expect(events).toEqual(["catalog"]);
 controller.abort();await expect(runFiniteMcpModelV1("note",controller.signal,ports)).rejects.toThrow();expect(events).toEqual(["catalog"]);
});
