import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";

const root = process.cwd();
const owner = "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/";
const {createMcpServingCapacityV1} = await import(resolve(root, owner, "📡️stdio/🎟️capacity/serving.ts"));

test("catalog wait can yield a proved parent reservation before independently admitted stage completes", async () => {
 const source = readFileSync(resolve(root, owner, "🟦️.ts"), "utf8");
 expect(source).toContain("preparing=active(signal,async()=>{");
 expect(source).toContain("const status=await stage(mcpStagingTargetV1(target,mode),progress,signal,checkout)");
 const calls: string[] = [];
 const ownerCapacity = createMcpServingCapacityV1({serve:async()=>{calls.push("bounded-wait");return true;}, rebuild:async()=>{calls.push("rebook");return true;}});
 const end = await ownerCapacity.begin(new AbortController().signal);
 await Promise.resolve();
 try { expect(calls).toContain("bounded-wait"); } finally { end(); await ownerCapacity.close(); }
});

test("real startup reaches independently scheduled catalog while parent stays booked", async () => {
 const ts = (await import("typescript")).default;
 const source = readFileSync(resolve(root, owner, "🟦️.ts"), "utf8");
 const ast = ts.createSourceFile("mcp.ts", source, ts.ScriptTarget.Latest, true);
 const declaration = ast.statements.find((node: any) => ts.isFunctionDeclaration(node) && node.name?.text === "servePublishedMcpStdioV1");
 if (!declaration) throw Error("live MCP startup function required");
 const text = declaration.getText(ast).replace(/^\s*const \{[^\n]+await import\([^\n]+$/gmu, "");
 const code = ts.transpileModule(text.replace(/^export /gmu, ""), {compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText;
 const {evaluateGeneratedSourceV1} = await import(resolve(root, "🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts"));
 const {createMcpCatalogStageGateV1} = await import(resolve(root, owner, "📡️stdio/📦️component-models/⏳️catalog-stage/🟦️.ts"));
 const calls: string[] = [], signal = new AbortController().signal;
 const gateway = async (port: any) => { try { return await port.stage(()=>{}, signal, ()=>{}); } finally { port.onStop(); } };
 const actual = evaluateGeneratedSourceV1(code, "servePublishedMcpStdioV1", {createMcpServingCapacityV1,createMcpCatalogStageGateV1,awaitMcpServiceCapacityV1:async()=>{},mcpStagingTargetV1:(target:string)=>target,readBuildMode:(mode:string)=>mode,createRequestedIssuedResourceControlV1:(_p:unknown,_t:unknown,active:AbortSignal)=>({signal:active}),serveWarmMcpGateway:gateway,withMcpHostDriverPolicy:(args:string[])=>args,MCP_MANIFEST_REL:"owner/Cargo.toml",MCP_BINARY_NAME:"semio-os-mcp",MCP_BINARY_TARGET:"mcp:build",MCP_STDIO_BUILD_MODE_V1:"prototype",process:{platform:"linux",env:{},stdin:{},stdout:{}},requireMcpBinary:()=>"/mcp"});
 const stage=async(target:string)=>{calls.push("stage:"+target);expect(calls).toContain("bounded-wait");return 0;};
 const port={serve:async()=>{calls.push("bounded-wait");return true;},rebuild:async()=>{calls.push("rebook");return true;}};
 await actual("/live",[],{capabilities:{buildMode:"prototype"}},{},{SEMIO_OS_MCP_BIN:"/mcp"},"catalog:generate",stage,undefined,undefined,undefined,undefined,port);
});
