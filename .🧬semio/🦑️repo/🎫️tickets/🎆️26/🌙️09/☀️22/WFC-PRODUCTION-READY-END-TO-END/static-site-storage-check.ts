import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve, join } from "node:path";
import Ajv from "ajv";
import schema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧬️schema/🔣️.json" with { type: "json" };
import { siteShellEnvironmentV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🐚️shell-environment/🟦️.ts";
import { siteStorageDefinesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts";
import cases from "./static-site-storage-cases.json" with { type: "json" };
const root=resolve(import.meta.dir,"../../../../../../../✏️s/🧑‍💻dev/🎭️variants"), validate=new Ajv({strict:false}).compile(schema);
assert.equal(new Set(cases.map(row=>row.name)).size,cases.length);
for(const row of cases){const site=JSON.parse(await readFile(join(root,row.name,"🌐️site/🔣️.json"),"utf8"));assert.ok(validate(site),JSON.stringify(validate.errors));assert.equal(site.releaseAssets,undefined,row.name);assert.equal(site.staticLocalStorage,row.staticLocalStorage,row.name);const environment=siteShellEnvironmentV1(site,{});assert.deepEqual(siteStorageDefinesV1("build",undefined,{...environment,SEMIO_STATIC_SITE:"1"}),{"import.meta.env.VITE_S_DATA_DIR":'"/@browser"',"import.meta.env.VITE_S_BROWSER_STORE":'"1"'},row.name);}
console.log(JSON.stringify({cases:cases.length,oracle:"ajv",result:"passed"}));
