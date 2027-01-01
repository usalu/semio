/** 🔬 Binds lazy Type source admission to its native test imports. */
import {plugin} from "bun";
import {typeSourceDemandUpdates} from "./ifc-r405-type-source-demand.ts";
const {delta,upstream}=await typeSourceDemandUpdates(),updates=new Map([...upstream,...delta]);
const paths=[...updates.keys()].map(path=>path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&"));
plugin({name:"IFC Type source demand",setup(build){
 build.onLoad({filter:new RegExp("^(?:"+paths.join("|")+")$")},args=>({contents:updates.get(args.path)!,loader:"ts"}));
}});
