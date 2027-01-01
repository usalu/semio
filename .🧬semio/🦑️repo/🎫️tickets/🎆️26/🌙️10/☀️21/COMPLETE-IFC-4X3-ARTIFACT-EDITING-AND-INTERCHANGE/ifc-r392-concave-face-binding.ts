/** 🧪 Binds only the verified coplanar predecessor delta and the trimmed-face candidate. */
import {dirname} from "node:path";
import {plugin} from "bun";
import {concaveFaceUpdates} from "./ifc-r392-concave-face.ts";
const updates=await concaveFaceUpdates();
plugin({name:"r392-concave-face",setup(builder){
 for(const [path,contents] of updates)
  builder.onLoad({filter:new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$")},()=>({contents,loader:"ts",resolveDir:dirname(path)}));
}});
