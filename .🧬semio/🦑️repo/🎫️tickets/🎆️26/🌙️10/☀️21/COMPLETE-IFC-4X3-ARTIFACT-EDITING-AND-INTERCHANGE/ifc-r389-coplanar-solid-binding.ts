/** 🧪 Binds the coplanar shell test to the exact candidate source. */
import {dirname} from "node:path";
import {plugin} from "bun";
import {coplanarSolidUpdates,planar} from "./ifc-r389-coplanar-solid.ts";
const contents=(await coplanarSolidUpdates()).get(planar)!;
plugin({name:"r389-coplanar-solid-test",setup(builder){
 builder.onLoad({filter:/planar-convex-solid[.]ts$/u},({path})=>path===planar?{contents,loader:"ts",resolveDir:dirname(path)}:undefined);
}});
