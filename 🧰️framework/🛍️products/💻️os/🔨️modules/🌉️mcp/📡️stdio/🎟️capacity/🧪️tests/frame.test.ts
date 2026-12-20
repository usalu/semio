import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{createScriptProcessEnvelope,scriptInvocationEnvironment,withScriptInvocationCapacityV1,withScriptProcessEnvelope}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{withMcpBuildCapacityV1,type McpBuildGateV1}from"../🟦️.ts";
import rows from"./frame.json" with{type:"json"};

test("the issued staging frame reaches invocation descendants without mutating other work",async()=>{
 using db=new Database(":memory:");for(const row of rows){const environment={SEMIO_HOST_CAPACITY_GRANT:row.outer},gate:McpBuildGateV1=async(_options,body)=>body({id:row.stage,jobs:1,cpu:1,reservedMegabytes:2048,plan:{} as never,inherited:false,adopted:false,bypassed:false,environment:{SEMIO_HOST_CAPACITY_GRANT:row.stage}}),signal=new AbortController().signal;
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:mcp-frame",maximumElapsedMilliseconds:30000},{workspaceRoot:process.cwd()},Date.now()),async invocation=>withScriptInvocationCapacityV1(invocation,environment,async()=>{
   let entered!:()=>void,release!:()=>void;const ready=new Promise<void>(done=>entered=done),held=new Promise<void>(done=>release=done);
   const stage=withMcpBuildCapacityV1(row.name,signal,()=>{},async()=>{const projected=scriptInvocationEnvironment(invocation,environment);expect(projected.SEMIO_HOST_CAPACITY_GRANT).toBe(row.stage);expect(environment.SEMIO_HOST_CAPACITY_GRANT).toBe(row.outer);entered();await held;},{gate,environment,invocation});
   await ready;expect(scriptInvocationEnvironment(invocation,environment).SEMIO_HOST_CAPACITY_GRANT).toBe(row.outer);release();await stage;
   expect(scriptInvocationEnvironment(invocation,environment).SEMIO_HOST_CAPACITY_GRANT).toBe(row.outer);
  }));
  const oracle=db.query("select json_extract(?1,'$.stage') stage,json_extract(?1,'$.outer') parent").get(JSON.stringify(row))as{stage:string;parent:string};expect(oracle).toEqual({stage:row.stage,parent:row.outer});expect(environment.SEMIO_HOST_CAPACITY_GRANT).toBe(row.outer);
 }
});
