/** 🧰 Uses only the two rebased retained-property candidate sources. */
import {dirname} from "node:path";
import {updates} from "./ifc-standalone-r353-portable.ts";

Bun.plugin({name:"retained-property-virtual",setup(builder){
  for(const [path,contents] of updates){
    const quoted=Array.from(path,char=>".*+?^${}()|[]\\".includes(char)?"\\"+char:char).join("");
    builder.onLoad({filter:new RegExp("^"+quoted+"$")},()=>({contents,loader:"ts",resolveDir:dirname(path)}));
  }
}});
