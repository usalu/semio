/** 🧪 Virtualizes only the two decimal authority sources for verification. */
import {dirname,resolve} from "node:path";
import {updates} from "./ifc-standalone-r350-portable.ts";

Bun.plugin({name:"ifc-column-decimal-virtual",setup(builder){
  builder.onResolve({filter:/[.]ts$/u},({path,importer})=>{
    const absolute=resolve(importer?dirname(importer):process.cwd(),path);
    if(updates.has(absolute))return {path:absolute};
  });
  for(const [path,contents] of updates){
    const quoted=[...path].map(char=>".*+?^${}()|[]\\".includes(char)?"\\"+char:char).join("");
    builder.onLoad({filter:new RegExp("^"+quoted+"$")},()=>({contents,loader:"ts",resolveDir:dirname(path)}));
  }
}});
