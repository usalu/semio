import { readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { limitsReadCrateV1, limitsMeasureCrateV1, limitsRefusalV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts";
const root = process.cwd();
const workspace = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout";
const manifest = Bun.TOML.parse(readFileSync(join(root,workspace,"Cargo.toml"),"utf8")) as {workspace:{members:string[]}};
let measured = 0;
for (const member of manifest.workspace.members) {
 const path = relative(root,join(root,workspace,member,"Cargo.toml"));
 const crate = limitsReadCrateV1(root,path);
 if (!crate || crate.name < "semio-s-artifact-layout-layout-editor") continue;
 const closure = await limitsMeasureCrateV1(root,crate,{kinds:["lib","bin","build"]});
 if (!closure) { console.log("UNREAD",crate.name,path); continue; }
 measured++;
 const failure = limitsRefusalV1(crate,closure);
 if (failure) console.log("REFUSAL",crate.name,closure.physical.bytes.value,failure.message);
 else if (closure.physical.bytes.value > 230000) console.log("NEAR",crate.name,closure.physical.bytes.value);
}
console.log("MEASURED",measured);
