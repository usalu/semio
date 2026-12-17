import{test,expect}from"bun:test";
import Ajv from"ajv";
import{rootDevHubRequestV1}from"../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🟦️.ts";
import schema from"../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json" with{type:"json"};
import fixture from"./hub-scheduler-cut.json" with{type:"json"};
test("scheduler cut requires a distinct explicit held product request",()=>{const validate=new Ajv({strict:false}).compile(schema.$defs.HubRequest);for(const row of fixture.cases){const parsed=rootDevHubRequestV1(row.args);expect(parsed!==null).toBe(row.accepted);if(parsed){expect(validate(parsed)).toBe(true);expect(parsed.sourceCutDigest).toBe(fixture.product);expect((parsed as {schedulerCutDigest?:string}).schedulerCutDigest).toBe(fixture.scheduler);}}expect(validate({schedulerCutDigest:fixture.scheduler})).toBe(false);});
