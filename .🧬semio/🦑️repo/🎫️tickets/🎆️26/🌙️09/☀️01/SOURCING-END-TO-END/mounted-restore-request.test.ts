import{test,expect}from"bun:test";
import Ajv2020 from"ajv/dist/2020";
import schema from"../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️restore/🧬️schema/🔣️.json";
import cases from"./mounted-restore-request.json";
import{readMountedRustRestoreRequestV1}from"../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️restore/🟦️.ts";
test("mounted Rust restore request matches the independent schema",()=>{const validate=new Ajv2020({strict:false}).compile(schema);for(const row of cases){expect(validate(row.request)).toBe(row.valid);if(row.valid)expect(readMountedRustRestoreRequestV1(row.request)).toEqual(row.request);else expect(()=>readMountedRustRestoreRequestV1(row.request)).toThrow();}});
