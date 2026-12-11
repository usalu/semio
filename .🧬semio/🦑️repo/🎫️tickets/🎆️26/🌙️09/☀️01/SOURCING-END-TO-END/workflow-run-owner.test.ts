import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {resolve} from "node:path";
const root="🧰️framework/🛍️products/💻️os/🔨️modules/🏃️run";
const {readWorkflowRunRequestV1}=await import(resolve(root,"🏗️bootstrap/🟦️.ts"));
const digest="4".repeat(64),argv=["--host-driver-policy","work policy.json","fixture.studio","--watch"];

test("the managed Workflow owner admits a unique plugin roster and preserves forwarded app arguments",()=>{
 const db=new Database(":memory:");
 try{
  const unique=db.query("SELECT COUNT(DISTINCT value) AS count FROM json_each(?)");
  for(const input of [["sourcing","puzzle"],["puzzle","sourcing","stdio-text"],["puzzle","puzzle"]]){
   const request=[digest,input.join(","),"--",...argv];
   if(unique.get(JSON.stringify(input)).count!==input.length){expect(()=>readWorkflowRunRequestV1(request)).toThrow();continue;}
   const actual=readWorkflowRunRequestV1(request);
   expect(actual.sourceDigest).toBe(digest);
   expect([...actual.pluginIds]).toEqual(input);
   expect(actual.args).toEqual(argv);
  }
  expect(readWorkflowRunRequestV1(["--capture","sourcing,puzzle","--",...argv]).sourceDigest).toBeUndefined();
  for(const invalid of [[digest,"sourcing",...argv],["A".repeat(64),"sourcing","--",...argv],[digest,"..","--",...argv],[digest,"sourcing","--",...argv,"--component-models","other.json"],[digest,"sourcing","--",...argv,"--component-models=other.json"]]){
   expect(()=>readWorkflowRunRequestV1(invalid)).toThrow();
  }
 }finally{db.close();}
});


test("the root command issues release authority for the original Workflow arguments",async()=>{
 const commands="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
 const {rootDevWorkflowFreshCapabilitiesV1}=await import(resolve(commands,"🎛️commands/🛠️dev/🌱️birth/🟦️.ts"));
 const {readNativeCallerAuthorityV1}=await import(resolve(commands,"⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts"));
 const original=["dev","workflow",digest,"sourcing,puzzle","--",...argv];
 const env={...process.env,SEMIO_BUILD_MODE:undefined,SEMIO_SCRIPT_CAPABILITIES:undefined};
 const caps=await rootDevWorkflowFreshCapabilitiesV1(process.cwd(),original,env);
 expect(caps?.buildMode).toBe("release");
 const authority=readNativeCallerAuthorityV1(caps);
 expect(authority.original.arguments).toEqual(["repo",...original]);
 expect(await rootDevWorkflowFreshCapabilitiesV1(process.cwd(),["dev","unrelated"],env)).toBeNull();
});
