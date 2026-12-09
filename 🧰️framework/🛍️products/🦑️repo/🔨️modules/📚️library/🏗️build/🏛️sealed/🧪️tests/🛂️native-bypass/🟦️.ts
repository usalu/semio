import{expect,test}from"bun:test";
import{readFileSync}from"node:fs";
import{implementationModeV1,sealedPolicyV1}from"../../🟦️.ts";
import cases from"../../../../../⌨️cli/🧪️tests/🧫️fixtures/🚪️entrypoint/seal-promotion.json"with{type:"json"};

const entrypoint=readFileSync(new URL("../../../../../⌨️cli/🧭️repo-cli/🚪️entrypoint/🦀️.rs",import.meta.url),"utf8");

test("the public environment vectors that request a promotion are the ones the sealed mode reads as promote",()=>{
 for(const row of cases){
  const environment={[sealedPolicyV1.modeVariable]:row.value??undefined};
  if(row.value==="live"){expect(()=>implementationModeV1(environment),String(row.value)).toThrow();continue;}
  expect(implementationModeV1(environment)==="promote",String(row.value)).toBe(row.promotion);
 }
});

test("the native build entry declines a promotion request before any native handler can answer it",()=>{
 const body=entrypoint.slice(entrypoint.indexOf("pub fn run_native_build("));
 expect(body.slice(0,body.indexOf("\n}\n")).split("\n").slice(1,3).join("\n")).toContain("if promotion_requested(");
 expect(entrypoint).toContain("promotion_requests_match_public_environment_vectors");
});
