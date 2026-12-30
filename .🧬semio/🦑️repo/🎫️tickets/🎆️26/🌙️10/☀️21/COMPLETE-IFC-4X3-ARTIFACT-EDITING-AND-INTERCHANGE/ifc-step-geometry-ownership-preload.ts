import {dirname,resolve} from "node:path";
import {plugin} from "bun";
import {updates} from "./ifc-step-geometry-ownership-portable.ts";

plugin({
  name:"owned-step-test",
  setup(builder){
    builder.onLoad({filter:/(?:geometry|app)[.]ts$/u},({path})=>{
      const contents=updates.get(resolve(path));
      if(contents!==undefined)return {contents,loader:"ts",resolveDir:dirname(path)};
    });
  },
});
