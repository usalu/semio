/** 🔬 Binds the exact rotation projection to its native test imports. */
import {plugin} from "bun";
import {rotationSourceUpdates} from "./ifc-r404-rotation-source.ts";
const {delta,upstream}=await rotationSourceUpdates(),updates=new Map([...upstream,...delta]);
const paths=[...updates.keys()].map(path=>path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&"));
plugin({name:"IFC rotation source slots",setup(build){
 build.onLoad({filter:new RegExp("^(?:"+paths.join("|")+")$")},args=>({contents:updates.get(args.path)!,loader:"ts"}));
}});
