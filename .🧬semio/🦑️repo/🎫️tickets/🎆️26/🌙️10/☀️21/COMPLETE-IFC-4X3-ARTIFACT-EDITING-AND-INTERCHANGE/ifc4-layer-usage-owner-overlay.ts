/** 🧱 Add bounded IFC4 layer usage to the read-only occurrence owner. */
import {existsSync,readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
import {directOccurrenceOwnerUpdates} from "./ifc4-direct-occurrence-material-owner-overlay.ts";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io"),occurrence=resolve(root,"occurrence-material-proof.ts"),layer=resolve(root,"layer-usage-proof.ts");
const one=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("layer usage owner anchor "+a);return s.replace(a,()=>b)};
export function layerUsageOwnerUpdates(){
 const updates=existsSync(occurrence)?new Map([[occurrence,readFileSync(occurrence,"utf8")]]):directOccurrenceOwnerUpdates();let source=updates.get(occurrence)!;
 source=one(source,'import {inspectInheritedTypeMaterial} from "./inherited-material-proof.ts";','import {inspectInheritedTypeMaterial} from "./inherited-material-proof.ts";\nimport {inspectLayerUsage} from "./layer-usage-proof.ts";');
 source=one(source,'if(!material||material.name!=="IFCMATERIAL"||!ifc4SelectAccepts("IFCMATERIALSELECT",material.name))throw Error("ifc.occurrence-material.material");','if(!material||!ifc4SelectAccepts("IFCMATERIALSELECT",material.name))throw Error("ifc.occurrence-material.material");if(material.name==="IFCMATERIALLAYERSETUSAGE"){const layerUsage=await inspectLayerUsage(snapshot,material,entities,revision,current,control);check();return{scope:"occurrence" as const,occurrence,relation:direct.entity.id,material:material.id,value:layerUsage.setName??"",affected:seen.size,layerUsage}}if(material.name!=="IFCMATERIAL")throw Error("ifc.occurrence-material.material");');
 updates.set(occurrence,source);updates.set(layer,readFileSync(resolve(import.meta.dirname,"ifc4-layer-usage-proof.ts"),"utf8"));return updates;
}
export function register(){const updates=layerUsageOwnerUpdates();plugin({name:"layer-usage-owner",setup(build){build.onResolve({filter:/(occurrence-material-proof|layer-usage-proof)[.]ts$/},args=>({path:resolve(args.resolveDir??dirname(args.importer),args.path)}));for(const [path,source] of updates){const filter=new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$");build.onLoad({filter},()=>({contents:source,loader:"ts",resolveDir:dirname(path)}))}}})}
