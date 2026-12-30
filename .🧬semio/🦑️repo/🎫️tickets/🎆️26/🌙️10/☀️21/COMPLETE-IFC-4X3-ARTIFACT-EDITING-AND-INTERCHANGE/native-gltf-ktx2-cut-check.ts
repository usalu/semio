import {readFileSync,existsSync} from "node:fs";
import {join,resolve} from "node:path";
import {createHash} from "node:crypto";

const root=resolve(process.argv[2]??"."),base=join(root,"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any"),scene=join(base,"🚪️io/🎬️scene-assembly"),main=readFileSync(join(scene,"🦀️.rs"),"utf8"),hash=(value:string)=>createHash("sha256").update(value).digest("hex"),active=main.includes('mod preview;');
const result:Record<string,unknown>={root,sceneSha256:hash(main),active};
if(active){
 const material=readFileSync(join(scene,"🎨️material/🦀️.rs"),"utf8"),body=readFileSync(join(scene,"🧵️body/🦀️.rs"),"utf8"),manifest=readFileSync(join(base,"🧬️schema/📦️packages/🦀️rust/Cargo.toml"),"utf8");
 const checks={previewModule:existsSync(join(scene,"🏞️preview/🦀️.rs")),decoderPackage:existsSync(join(base,"🚪️io/🧱️ktx2/📦️packages/🦀️rust/Cargo.toml")),decoderDependency:manifest.includes("semio-s-artifact-stdio-gltf-ktx2"),fixture:existsSync(join(base,"🚪️io/🧱️ktx2/🧪️tests/🧫️fixtures/ktx2.json")),materialBasisu:material.includes("BASISU")&&material.includes("Ktx2"),imageBodyConversion:body.includes("preview::png")};
 result.checks=checks;result.complete=Object.values(checks).every(Boolean);if(!result.complete)process.exitCode=1;
}
console.log(JSON.stringify(result,null,2));
