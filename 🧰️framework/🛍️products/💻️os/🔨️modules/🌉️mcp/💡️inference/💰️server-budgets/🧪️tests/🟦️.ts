/** 💰️ BigInt and AJV reproduce the gateway's derived revisions and server caps from the shared fixture. */
import Ajv from "ajv";
import {expect,test} from "bun:test";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import component from "../../../🧬️schema/🔣️.json" with {type:"json"};

test("derived revisions are the leading 52 bits of the content digest",()=>{
  for(const row of fixture.revisions)expect(Number(BigInt(`0x${row.contentSha256}`)>>204n)).toBe(row.revision);
});

test("the published schema caps are the server caps and need only the inference and the artifact",()=>{
  const ajv=new Ajv({strict:false,allErrors:true});ajv.addSchema(component,"mcp-data");
  const run=ajv.compile({$ref:"mcp-data#/$defs/InferenceRunInput"});
  const request={artifactId:"record-a",inferenceSchema:"test.compute"};
  expect(run(request)).toBe(true);
  expect(run({...request,...fixture.maximums})).toBe(true);
  expect(run({...request,...fixture.defaults})).toBe(true);
  expect(run({...request,workUnits:fixture.maximums.workUnits+1})).toBe(false);
  expect(run({...request,maximumElapsedMilliseconds:fixture.maximums.maximumElapsedMilliseconds+1})).toBe(false);
  for(const[axis,bound]of Object.entries(fixture.maximums.retainedPolicy))expect(run({...request,retainedPolicy:{...fixture.maximums.retainedPolicy,[axis]:bound+1}})).toBe(false);
});
