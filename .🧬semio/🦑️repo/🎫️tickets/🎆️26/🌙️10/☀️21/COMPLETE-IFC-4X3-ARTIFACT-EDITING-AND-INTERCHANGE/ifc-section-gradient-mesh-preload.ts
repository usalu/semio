/** 🧰 Evaluates the native geometry overlay in its repository modules. */
import {dirname,resolve} from "node:path";
import {gradientMeshUpdates} from "./ifc-section-gradient-mesh-overlay.ts";
const sources=await Bun.file(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry/gradient-path.ts")).exists()?new Map<string,string>():gradientMeshUpdates();
if(sources.size)Bun.plugin({name:"ifc-gradient-mesh-candidate",setup(builder){
  builder.onResolve({filter:/(?:gradient-path|alignment-planar-pose)[.]ts$/u},({path,importer})=>{
    const linked=resolve(dirname(importer),path);
    if(sources.has(linked))return {path:linked};
  });
  builder.onLoad({filter:/(?:geometry|sectioned-solid|type-preview|gradient-path|alignment-planar-pose)[.]ts$/u},({path})=>{
    const contents=sources.get(resolve(path));
    if(contents!==undefined)return {contents,loader:"ts",resolveDir:dirname(path)};
  });
}});
