/** 🧪 Binds native reentrant shell tests to the verified source delta. */
import {dirname} from "node:path";
import {plugin} from "bun";
import {reentrantSolidUpdates} from "./ifc-r391-reentrant-solid.ts";
const updates=await reentrantSolidUpdates();
plugin({name:"r391-reentrant-solid-test",setup(builder){
 builder.onLoad({filter:/(?:planar-convex-solid|closed-solid-preview)[.]ts$/u},({path})=>{
  const contents=updates.get(path);
  if(contents)return {contents,loader:"ts",resolveDir:dirname(path)};
 });
}});
