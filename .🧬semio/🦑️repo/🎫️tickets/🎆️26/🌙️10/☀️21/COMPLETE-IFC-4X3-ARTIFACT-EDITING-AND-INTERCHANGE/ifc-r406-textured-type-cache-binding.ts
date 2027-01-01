/** 🔬 Binds the Type texture retention policy to its native fixture. */
import {plugin} from "bun";
import {texturedTypeCacheUpdates} from "./ifc-r406-textured-type-cache.ts";
const {delta}=await texturedTypeCacheUpdates(),paths=[...delta.keys()].map(path=>path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&"));
plugin({name:"IFC Type texture cache",setup(build){
 build.onLoad({filter:new RegExp("^(?:"+paths.join("|")+")$")},args=>({contents:delta.get(args.path)!,loader:"ts"}));
}});
