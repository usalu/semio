import {plugin} from "bun";
import {dirname} from "node:path";
import {updates} from "./ifc-standalone-r279-portable.ts";

plugin({
 name:"ifc-collinear-grid-test-source",
 setup(builder) {
  builder.onLoad({filter:/(?:grid-placement|axis-preview)[.]ts$/u},({path})=>{
   const contents=updates.get(path);
   return contents===undefined?undefined:{contents,loader:"ts",resolveDir:dirname(path)};
  });
 }
});
await import("./ifc-grid-collinear.test.ts");
