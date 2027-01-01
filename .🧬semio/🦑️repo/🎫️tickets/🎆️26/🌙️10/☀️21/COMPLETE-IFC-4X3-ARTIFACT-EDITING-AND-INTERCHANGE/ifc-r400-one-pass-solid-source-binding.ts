/** 🔬 Binds the voided AdvancedBrep sources to their native test imports. */
import {plugin} from "bun";
import {onePassSolidUpdates} from "./ifc-r400-one-pass-solid-source.ts";

const updates=await onePassSolidUpdates();
const paths=[...updates.keys()].map(path=>path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&"));
plugin({name:"single-pass IFC coordinates",setup(build){
 build.onLoad({filter:new RegExp("^(?:"+paths.join("|")+")$")},args=>({contents:updates.get(args.path)!,loader:"ts"}));
}});
