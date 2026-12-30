import {existsSync,readdirSync} from "node:fs";
import {repositoryCachePartitionRootV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import {frameworkOsViteArtifactInputsV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🟦️.ts";
const root=repositoryCachePartitionRootV1(process.cwd(),"products");
for(const mode of ["prototype","release"]){const rows=frameworkOsViteArtifactInputsV1(root,{version:1,mode,renderer:"react",command:"serve",engines:"renderer"});console.log(JSON.stringify({mode,rows:rows.map(r=>({...r,exists:existsSync(r.path),entries:existsSync(r.path)?readdirSync(r.path).slice(0,12):[]}))}));}
