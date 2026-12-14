import { Database } from "bun:sqlite";
import { strict as assert } from "node:assert";
import { readCargoCompilerConfigurationV1, admitCargoEffectiveCompilerFlagsV1 } from "./../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/⚙️configuration/🎟️admission/🟦️.ts";
import { sameRepositoryCompilerEnvironmentV1 } from "./../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/🌍️environment/🟦️.ts";
import fixture from "./../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/⚙️configuration/🎟️admission/🧪️tests/wasip2-generics.json" with { type: "json" };
import rows from "./../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/🌍️environment/🧪️tests/issued.json" with { type: "json" };
const db = new Database(":memory:");
for (const row of fixture.cases) { const expected=Boolean(db.query("select ?='wasm32-wasip2' and ?='rustflags' and ?='share-generics=yes'").values(row.target,row.receiver,row.value)[0]![0]); let actual=true; try { readCargoCompilerConfigurationV1(JSON.stringify({target:{[row.target]:{[row.receiver]:['-Z',row.value]}}})); } catch { actual=false; } assert.equal(actual,expected); }
const flags=['-Z','threads=0','-Z','share-generics=yes'];
for (const row of fixture.effective) { const expected=Boolean(db.query("select ?='wasm32-wasip2' and ?=1 and ?=0").values(row.target,Number(row.exact),Number(row.override))[0]![0]); let actual=true; try { admitCargoEffectiveCompilerFlagsV1(flags,'rustc',row.target,row.exact?flags:['-Z','threads=0'],row.override); } catch { actual=false; } assert.equal(actual,expected); }
for (const row of rows) assert.equal(sameRepositoryCompilerEnvironmentV1(row.left,row.right),row.same);
db.close(); console.log('Compiler admission oracle passed');
