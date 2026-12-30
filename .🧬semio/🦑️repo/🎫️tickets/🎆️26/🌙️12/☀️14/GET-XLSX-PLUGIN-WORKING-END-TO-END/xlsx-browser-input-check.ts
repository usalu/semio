import {resolve,join} from "node:path";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {pathToFileURL} from "node:url";
const root=process.cwd(),cut=process.argv[2]&&resolve(process.argv[2]);
const load=(p:string)=>import(pathToFileURL(join(root,p)).href);
const [{distributionArtifactInputsV1},{runtimeAssetStageTrees},{browserToolDeliveriesV1},{nativeSiteToolSelectionV1},{frameworkOsViteArtifactInputsV1,frameworkOsViteArtifactPathsV1}]=await Promise.all([
 load("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🧩️engines/🟦️.ts"),
 load("🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets/🚚️staging/🟦️.ts"),
 load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-tools/🟦️.ts"),
 load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/📋️plan/🟦️.ts"),
 load("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🟦️.ts")]);
const products=resolve("/products"),env={SEMIO_SITE_ENGINES:process.env.SEMIO_SITE_ENGINES??""};
const inputs=distributionArtifactInputsV1(products,"release",env,[],false),trees=runtimeAssetStageTrees(products,"release").filter((x:any)=>x.files.length),deliveries=browserToolDeliveriesV1(products,"release"),font=frameworkOsViteArtifactInputsV1(products,{version:1,mode:"release",renderer:"react",command:"serve",engines:"none"})[0],outputs=(x:any[])=>x.map(({path,owner})=>({path,owner}));
const ids=nativeSiteToolSelectionV1({version:1,inputs:outputs(inputs),tools:deliveries.map((x:any)=>({id:x.id,path:x.request.path,owner:x.request.owner})),canvas:frameworkOsViteArtifactPathsV1(products,"release").canvas.map((x:any)=>({path:x.root,owner:x.owner})),font:{path:font.path,owner:font.owner}});
const files=[...new Set<string>([...trees.flatMap((x:any)=>x.files.map((f:any)=>f.source)),"🧰️framework/🔨️modules/🖼️canvas/🔤️fonts/🦀️.rs","🧰️framework/🔨️modules/🖼️canvas/🔤️fonts/📦️packages/🦀️rust/Cargo.toml","🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/📦️packages/🦀️rust/Cargo.toml"])]
console.log(JSON.stringify({effectiveEngines:env.SEMIO_SITE_ENGINES,ids,trees:trees.map((x:any)=>({owner:x.owner,destination:x.destination,files:x.files})),font:"🧰️framework/🔨️modules/🖼️canvas/🔤️fonts/🦀️.rs",warning:"Selection uses current implementation and effective environment; byte comparisons are observations, not proof of consumed input or publication provenance."},null,2));
if(cut)for(const path of files){try{const [a,b]=await Promise.all([readFile(join(root,path)),readFile(join(cut,path))]);const hash=(v:Buffer)=>createHash("sha256").update(v).digest("hex");console.log(JSON.stringify({path,live:hash(a),cut:hash(b),equal:a.equals(b)}));}catch(e){console.log(JSON.stringify({path,error:String(e)}));process.exitCode=1;}}
