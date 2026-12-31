/** 🧰 Uses final runtime and checked regression cases without touching ordinary files. */
import {dirname,resolve} from "node:path";
import {updates} from "./ifc-standalone-r357-portable.ts";
import {columnQtoRegressionUpdates} from "./ifc-column-qto-regression-overlay.ts";

import {r336QtoRegressionUpdates} from "./ifc-r336-qto-regression-overlay.ts";

const virtual=r336QtoRegressionUpdates(columnQtoRegressionUpdates(updates));
Bun.plugin({name:"final-column-qto-regression",setup(builder){
  builder.onResolve({filter:/[.]ts$/u},({path,importer})=>{
    const absolute=resolve(importer?dirname(importer):process.cwd(),path);
    if(virtual.has(absolute))return {path:absolute};
  });
  for(const [path,contents] of virtual){
    const quoted=Array.from(path,char=>".*+?^${}()|[]\\".includes(char)?"\\"+char:char).join("");
    builder.onLoad({filter:new RegExp("^"+quoted+"$")},()=>({contents,loader:"ts",resolveDir:dirname(path)}));
  }
}});
