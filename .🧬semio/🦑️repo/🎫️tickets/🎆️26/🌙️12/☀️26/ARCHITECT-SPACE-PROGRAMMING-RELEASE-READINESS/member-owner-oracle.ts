import assert from "node:assert/strict";
import Ajv from "ajv";
const path=process.cwd()+"/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🪪️member-dialect/🧪️tests/🧫️fixtures/🔣️.json";
const fixture=await Bun.file(path).json(),owner={parentId:"parent-1",parentDialect:"s.test.parent@v1/*",slot:"content",childId:"child-1"};let checked=0;
for(const row of fixture.identityCases){const value={persistedId:row.persistedId,persistedOwner:row.persistedOwner};const valid=new Ajv().compile({const:{persistedId:"child-1",persistedOwner:row.expectedOwned?owner:null}});assert.equal(valid(value),row.accepted,row.id);checked++}console.log(`owner identity oracle: ${checked} cases passed`);
