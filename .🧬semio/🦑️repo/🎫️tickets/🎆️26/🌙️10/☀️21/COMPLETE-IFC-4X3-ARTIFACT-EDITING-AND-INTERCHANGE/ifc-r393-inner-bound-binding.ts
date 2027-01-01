/** 🧪 Binds the exact inner-bound candidate modules for native IFC tests. */
import {dirname} from "node:path";
import {plugin} from "bun";
import {innerBoundUpdates} from "./ifc-r393-inner-bound.ts";
const updates=await innerBoundUpdates();
plugin({name:"r393-inner-bound",setup(builder){
 for(const [path,contents] of updates)
  builder.onLoad({filter:new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$")},()=>({contents,loader:"ts",resolveDir:dirname(path)}));
}});
