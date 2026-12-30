/** 🧰 Virtualizes a native geometry module while its validation runs. */
import {dirname,resolve} from "node:path";
const native=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry");
export const target=resolve(native,"gradient-path.ts");
export const math=resolve(native,"alignment-planar-pose.ts");
const offered=new Map([[target,"ifc-section-gradient-path-candidate.ts"],[math,"ifc-section-gradient-math-candidate.ts"]]);
const files=new Map(await Promise.all([...offered].map(async ([name,file])=>[name,await Bun.file(resolve(import.meta.dirname,file)).text()] as const)));
if(!await Bun.file(target).exists())Bun.plugin({name:"ifc-gradient-path-candidate",setup(builder){
  builder.onResolve({filter:/(?:gradient-path|alignment-planar-pose)[.]ts$/u},({path,importer})=>{
    const linked=resolve(dirname(importer),path);
    if(files.has(linked))return {path:linked};
  });
  builder.onLoad({filter:/(?:gradient-path|alignment-planar-pose)[.]ts$/u},({path})=>{
    const contents=files.get(resolve(path));
    if(contents!==undefined)return {contents,loader:"ts",resolveDir:dirname(path)};
  });
}});
