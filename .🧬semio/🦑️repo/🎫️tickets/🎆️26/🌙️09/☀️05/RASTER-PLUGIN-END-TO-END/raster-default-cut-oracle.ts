import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import * as cut from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/📸️cut-flag/🟦️.ts";
import { rootDevPlaygroundRequestV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts";
const fixture=JSON.parse(readFileSync(new URL("./raster-default-cut-cases.json",import.meta.url),"utf8"));
const db=new Database(":memory:");
for(const row of fixture.cases){
 const a=row.argv;const expected=!!(db.query("select ?1=5 and ?2=\"dev\" and ?3=\"playground\" and ?4=\"raster\" and ?5=\"wgpu\" and ?6=\"prototype\" yes").get(a.length,...a.slice(0,5)) as {yes:number}).yes;
 if(expected!==row.default)throw Error("SQLite fixture mismatch");
 const actual=(cut as any).defaultPlaygroundSourceCutArgumentsV1(a);
 const wanted=expected?[...a,"--source-cut"]:a;
 if(JSON.stringify(actual)!==JSON.stringify(wanted))throw Error(`canonical argv mismatch: ${a}`);
 if(expected){if(rootDevPlaygroundRequestV1(actual)?.sourceCut!==true)throw Error("prepared request not admitted");const resumed=cut.sourceCutResumeArgumentsV1(actual,"a".repeat(64));if(resumed?.at(-1)!=="--source-cut="+"a".repeat(64))throw Error("exact cut resume refused");}
}
db.close();
const root=readFileSync("📜️script.ts","utf8");
const canonical=root.indexOf("const args = defaultPlaygroundSourceCutArgumentsV1(process.argv.slice(2))");
if(canonical<0||root.indexOf("rootCommandFreshCapabilitiesV1(WORKSPACE_ROOT,args",canonical)<canonical||root.indexOf("sourceCutOptionV1(args.at(-1))",canonical)<canonical)throw Error("root does not canonicalize before original authority and received routing");
console.log("all launcher cases passed");
