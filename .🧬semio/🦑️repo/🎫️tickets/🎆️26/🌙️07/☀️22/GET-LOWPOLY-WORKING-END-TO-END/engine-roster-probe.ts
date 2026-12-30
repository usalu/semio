import {frameworkOsEngineDeliveriesV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts";
import {repositoryCachePartitionRootDataV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import {existsSync} from "node:fs";import {join} from "node:path";
const root=repositoryCachePartitionRootDataV1(process.cwd(),"products");console.log(JSON.stringify(frameworkOsEngineDeliveriesV1(root,{version:1,mode:"release",facet:"renderer"}).map(x=>({id:x.id,path:x.root,marker:existsSync(join(x.root,".semio-artifact.json")),files:x.files.map(f=>[f,existsSync(join(x.root,f))])})),null,2));
