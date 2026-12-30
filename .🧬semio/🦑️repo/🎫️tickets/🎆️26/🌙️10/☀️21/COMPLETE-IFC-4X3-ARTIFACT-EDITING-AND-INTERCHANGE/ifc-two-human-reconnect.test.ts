/** 🔌 Checks the IFC reconnect witness against neutral cases and independent schema validation. */
import {expect,test} from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import {ifcTwoHumanReconnectComplete} from "./ifc-two-human-reconnect.ts";
import rows from "./ifc-two-human-reconnect-cases.json";
import schema from "./ifc-two-human-reconnect.schema.json";
test("neutral two-editor IFC witness cases are schema-valid and scoped",()=>{
 expect(new Ajv2020().compile(schema)(rows)).toBe(true);
 for(const row of rows)expect({id:row.id,accepted:ifcTwoHumanReconnectComplete(row.witness)}).toEqual({id:row.id,accepted:row.valid});
});
test("malformed evidence and non-root target fail closed",()=>{
 for(const bad of [null,{},[],{rows:null},false])expect(ifcTwoHumanReconnectComplete(bad)).toBe(false);
 const nonroot=structuredClone(rows[0]!.witness);nonroot.targetType="IFCMATERIAL";for(const output of nonroot.exports)output.type="IFCMATERIAL";expect(ifcTwoHumanReconnectComplete(nonroot)).toBe(false);
});
