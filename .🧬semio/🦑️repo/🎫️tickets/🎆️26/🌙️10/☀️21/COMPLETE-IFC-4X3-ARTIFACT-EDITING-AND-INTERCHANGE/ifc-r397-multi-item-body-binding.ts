/** 🔬 Binds the voided AdvancedBrep sources to their native test imports. */
import {plugin} from "bun";
import {multiBodyUpdates} from "./ifc-r397-multi-item-body.ts";

const updates=await multiBodyUpdates();
const paths=[...updates.keys()].map(path=>path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&"));
plugin({name:"multi-item IFC body",setup(build){
 build.onLoad({filter:new RegExp("^(?:"+paths.join("|")+")$")},args=>({contents:updates.get(args.path)!,loader:"ts"}));
}});
