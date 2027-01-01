/** 🔬 Binds the voided AdvancedBrep sources to their native test imports. */
import {plugin} from "bun";
import {dirname,resolve} from "node:path";
import {largerSolidUpdates} from "./ifc-r401-larger-solid-source.ts";

const updates=await largerSolidUpdates();
const paths=[...updates.keys()].map(path=>path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&"));
plugin({name:"larger IFC source",setup(build){
 build.onResolve({filter:/solid-source-limits[.]ts$/u},args=>{
  const path=resolve(dirname(args.importer),args.path);
  if(updates.has(path))return {path};
 });
 build.onLoad({filter:new RegExp("^(?:"+paths.join("|")+")$")},args=>({contents:updates.get(args.path)!,loader:"ts"}));
}});
