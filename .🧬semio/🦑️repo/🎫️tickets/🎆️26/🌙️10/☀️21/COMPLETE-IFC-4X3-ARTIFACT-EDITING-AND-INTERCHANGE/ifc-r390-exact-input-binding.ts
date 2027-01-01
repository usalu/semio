/** 🧪 Binds the exact source-pass regression to the new IFC certificate input owner. */
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
import {exactSolidUpdates} from "./ifc-r390-exact-input.ts";
const updates=await exactSolidUpdates();
plugin({name:"r390-exact-solid-input",setup(builder){
 builder.onResolve({filter:/ifc-exact-solid-input[.]ts$/u},({path,importer})=>{
  const target=resolve(dirname(importer),path);
  if(updates.has(target))return {path:target};
 });
 builder.onLoad({filter:/(?:ifc-exact-solid-input|authored-closed-solid|planar-convex-solid|closed-solid-preview)[.]ts$/u},({path})=>{
  const contents=updates.get(path);
  if(contents)return {contents,loader:"ts",resolveDir:dirname(path)};
 });
}});
