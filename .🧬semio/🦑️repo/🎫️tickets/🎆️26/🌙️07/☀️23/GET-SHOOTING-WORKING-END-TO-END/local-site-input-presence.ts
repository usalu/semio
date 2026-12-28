import { lstat } from "node:fs/promises";
import { resolve } from "node:path";
import { distributionArtifactInputsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🧩️engines/🟦️.ts";
import { frameworkOsEngineDeliveriesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts";
import { runtimeAssetStageTrees } from "../../../../../../../🧰️framework/🔨️modules/🖼️canvas/📦️packages/🟦️typescript/🔌️runtime-assets/🚚️staging/🟦️.ts";
const root=resolve(process.cwd(),".cache/b/p/m");
const rows=distributionArtifactInputsV1(root,"release",{},[]);
for(const row of rows){try{const s=await lstat(row.path);console.log(JSON.stringify({owner:row.owner,path:row.path,kind:s.isDirectory()?"directory":s.isFile()?"file":"other"}));}catch(e){if((e as NodeJS.ErrnoException).code!=="ENOENT")throw e;console.log(JSON.stringify({owner:row.owner,path:row.path,kind:"missing"}));}}

for(const row of frameworkOsEngineDeliveriesV1(root,{version:1,mode:"release",facet:"renderer"}))for(const name of row.files){const path=resolve(row.root,name);try{const st=await lstat(path);if(!st.isFile())console.log(JSON.stringify({engine:row.id,path,kind:"not-file"}));}catch(e){if((e as NodeJS.ErrnoException).code!=="ENOENT")throw e;console.log(JSON.stringify({engine:row.id,path,kind:"missing"}));}}
for(const tree of runtimeAssetStageTrees(root,"release"))for(const file of tree.files){const path=resolve(tree.root,typeof file==="string"?file:(file as any).name);try{await lstat(path)}catch(e){if((e as NodeJS.ErrnoException).code!=="ENOENT")throw e;console.log(JSON.stringify({owner:tree.owner,path,kind:"missing"}));}}
