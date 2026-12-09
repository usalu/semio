import {writeFileSync} from "node:fs";
import {readHostCapacityPolicyV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {sqliteHostOracleV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🔮️sqlite/🟦️.ts";
const path="/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧫️fixtures/🔣️.json";
const fixture=JSON.parse(await Bun.file(path).text()),policy=readHostCapacityPolicyV1(fixture.policy);
for(const key of ["cases","corpus","rampCases","rampCorpus"])for(const item of fixture[key])item.expect=JSON.parse(JSON.stringify(sqliteHostOracleV1(policy,item)));
writeFileSync(path,JSON.stringify(fixture,null,2)+"\n");
