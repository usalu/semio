/** 🧪 Binds native preview regression tests to the verified R387 successor source. */
import {dirname} from "node:path";
import {plugin} from "bun";
import {distinctSolidUpdates} from "./ifc-r388-distinct-solid.ts";
const updates=await distinctSolidUpdates();
plugin({name:"r388-distinct-solid-test",setup(builder){
 for(const [path,contents] of updates)
  builder.onLoad({filter:new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$")},()=>({contents,loader:"ts",resolveDir:dirname(path)}));
}});
