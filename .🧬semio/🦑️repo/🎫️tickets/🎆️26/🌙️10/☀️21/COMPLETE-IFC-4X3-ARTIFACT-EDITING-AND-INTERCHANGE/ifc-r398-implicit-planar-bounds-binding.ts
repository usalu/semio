/** 🔬 Binds the voided AdvancedBrep sources to their native test imports. */
import {plugin} from "bun";
import {implicitBoundsUpdates} from "./ifc-r398-implicit-planar-bounds.ts";

const updates=await implicitBoundsUpdates();
const paths=[...updates.keys()].map(path=>path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&"));
plugin({name:"implicit IFC planar bounds",setup(build){
 build.onLoad({filter:new RegExp("^(?:"+paths.join("|")+")$")},args=>({contents:updates.get(args.path)!,loader:"ts"}));
}});
