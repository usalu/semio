import {resolve} from "node:path";
import {specificOsDevBuildInventoryV1} from "../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/📦️packages/🟦️typescript/🏗️builder/🟦️.ts";
import {createFrameworkOsDevConfig} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/🏗️builder/🌐️vite/🟦️.ts";
import {stdioFormatClaimsVitePluginV1} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🧭️format-claims/🌐️vite/🟦️.ts";
const root=resolve(import.meta.dir,"../../../../../../.."),cut=resolve(root,".cache/b/p/m/c/09574429cf4ba33a5e7bd33d969149cfcaa92a441a2791e39bd6ede178dcc4ce/browser/prototype"),runtime=resolve(cut,"runtime/react/raster");
const config=createFrameworkOsDevConfig({inventory:{...specificOsDevBuildInventoryV1(),browserHost:()=>({moduleRoot:resolve(cut,"modules"),activationRoot:resolve(runtime,"activation"),extensionsRoot:resolve(runtime,"extensions")})},brands:[],browserSessionFactories:[],browserEntry:"/@fs/"+resolve(root,"✏️s/🧑‍💻dev/🎭️variants/🖨️raster/🚀️entry/🟦️.ts")});
export default async (...args:Parameters<typeof config>)=>{const result=await config(...args);return {...result,plugins:[stdioFormatClaimsVitePluginV1(root),...(result.plugins??[])]};};
