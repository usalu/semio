import { plugin } from "bun";
import { readFile } from "node:fs/promises";
import { dirname } from "node:path";
const extra=await readFile(new URL("./ifc-wall-opening-candidate.txt",import.meta.url),"utf8");
plugin({name:"opening-overlay",setup(build){
 build.onLoad({filter:/🏗️authoring\/wall\.ts$/},async args=>{
  let source=await readFile(args.path,"utf8");
  const before='import { ifcReal } from "../../🚪️io/step.ts";';
  if(source.split(before).length!==2)throw Error("opening overlay source drift");
  source=source.replace(before,'import { ifcReal, ifcNumber } from "../../🚪️io/step.ts";')+extra;
  return {contents:source,loader:"ts",resolveDir:dirname(args.path)};
 });
}});
