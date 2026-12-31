/** 🧰 Uses the exact imperial candidate and current test wire in an isolated Bun run. */
import {dirname,resolve} from "node:path";
import {updates} from "./ifc-standalone-r348-portable.ts";
import {inchColumnCaseUpdates} from "./ifc4-inch-column-case-overlay.ts";

const virtual=new Map([...updates,...inchColumnCaseUpdates()]);
Bun.plugin({name:"imperial-column-protocol-check",setup(builder){
  builder.onResolve({filter:/[.]ts$/u},({path,importer})=>{
    const absolute=resolve(importer?dirname(importer):process.cwd(),path);
    if(virtual.has(absolute))return {path:absolute};
  });
  for(const [path,contents] of virtual){
    const quoted=[...path].map(char=>".*+?^${}()|[]\\".includes(char)?"\\"+char:char).join("");
    builder.onLoad({filter:new RegExp("^"+quoted+"$")},()=>({contents,loader:"ts",resolveDir:dirname(path)}));
  }
}});
