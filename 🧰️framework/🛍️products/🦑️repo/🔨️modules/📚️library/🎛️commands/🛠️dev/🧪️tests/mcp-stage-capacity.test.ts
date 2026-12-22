import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import cases from"./mcp-stage-capacity.json" with{type:"json"};
import{readFileSync}from"node:fs";
import ts from"typescript";
import{createScriptProcessEnvelope,scriptInvocationEnvironment,withContainedScriptInvocationV1,withScriptInvocationCapacityV1,withScriptProcessEnvelope}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{withMcpBuildCapacityV1,type McpBuildGateV1}from"../../../../../../💻️os/🔨️modules/🌉️mcp/📡️stdio/🎟️capacity/🟦️.ts";

test("in-process MCP staging owners project their admitted invocation capacity",()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("dev.ts",source,ts.ScriptTarget.Latest,true),found:string[]=[];function visit(node:ts.Node){if(ts.isCallExpression(node)&&node.expression.getText(tree)==="withMcpBuildCapacityV1"&&/mcp staging|mcp source snapshot|mcp component model/u.test(node.arguments[0]?.getText(tree)??"")){const options=node.arguments[4];expect(options&&ts.isObjectLiteralExpression(options)).toBe(true);expect(options&&ts.isObjectLiteralExpression(options)&&options.properties.some(prop=>ts.isShorthandPropertyAssignment(prop)&&prop.name.text==="invocation")).toBe(true);found.push(node.arguments[0]!.getText(tree));}ts.forEachChild(node,visit);}visit(tree);expect(found).toHaveLength(4);
});
for(const row of cases)test(row.name,async()=>{
 const environment={SEMIO_HOST_CAPACITY_GRANT:row.parent,UNRELATED:"untouched"},gate:McpBuildGateV1=async(_options,body)=>body({id:row.stage,jobs:1,cpu:1,reservedMegabytes:2048,plan:{} as never,inherited:false,adopted:false,bypassed:false,environment:{SEMIO_HOST_CAPACITY_GRANT:row.stage}});using db=new Database(":memory:");
 const oracle=db.query("select ?1 child, ?2 other, ?2 after").get(row.stage,row.parent);expect(oracle).toEqual(row.expected);let child:string|undefined,other:string|undefined,after:string|undefined;
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:mcp-child",maximumElapsedMilliseconds:30000},{workspaceRoot:process.cwd()},Date.now()),async invocation=>withScriptInvocationCapacityV1(invocation,environment,async()=>{
  let entered!:()=>void,release!:()=>void;const ready=new Promise<void>(done=>entered=done),held=new Promise<void>(done=>release=done);const work=withMcpBuildCapacityV1("native",new AbortController().signal,()=>{},async()=>withContainedScriptInvocationV1(invocation,async nested=>{child=scriptInvocationEnvironment(nested,environment).SEMIO_HOST_CAPACITY_GRANT;entered();await held;return 0;}),{gate,environment,invocation});await ready;other=scriptInvocationEnvironment(invocation,environment).SEMIO_HOST_CAPACITY_GRANT;expect(environment).toEqual({SEMIO_HOST_CAPACITY_GRANT:row.parent,UNRELATED:"untouched"});release();expect((await work).status).toBe("completed");after=scriptInvocationEnvironment(invocation,environment).SEMIO_HOST_CAPACITY_GRANT;
 }));expect({child,other,after}).toEqual(row.expected);expect({child,other,after}).toEqual(oracle);
});
