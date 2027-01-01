/** 🔬 Binds the voided AdvancedBrep sources to their native test imports. */
import {plugin} from "bun";
import {ownedTopologyUpdates} from "./ifc-r399-owned-topology.ts";

const updates=await ownedTopologyUpdates();
const paths=[...updates.keys()].map(path=>path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&"));
plugin({name:"owned IFC topology",setup(build){
 build.onLoad({filter:new RegExp("^(?:"+paths.join("|")+")$")},args=>({contents:updates.get(args.path)!,loader:"ts"}));
}});
