/** 🔬 Binds the voided AdvancedBrep sources to their native test imports. */
import {plugin} from "bun";
import {dirname,resolve} from "node:path";
import {bodyOwnerIndexUpdates} from "./ifc-r402-body-owner-index.ts";

const updates=await bodyOwnerIndexUpdates();
const paths=[...updates.keys()].map(path=>path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&"));
plugin({name:"IFC body owner index",setup(build){
 build.onResolve({filter:/solid-source-limits[.]ts$/u},args=>{
  const path=resolve(dirname(args.importer),args.path);
  if(updates.has(path))return {path};
 });
 build.onLoad({filter:new RegExp("^(?:"+paths.join("|")+")$")},args=>({contents:updates.get(args.path)!,loader:"ts"}));
}});
