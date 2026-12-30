import {plugin} from "bun";
import {readFile} from "node:fs/promises";
import {dirname} from "node:path";
const extra=await readFile(new URL("./ifc-wall-multi-opening-candidate.txt",import.meta.url),"utf8")+await readFile(new URL("./ifc-wall-opening-edit-refactor-draft.txt",import.meta.url),"utf8");
plugin({name:"multi-opening-overlay",setup(build){build.onLoad({filter:/🏗️authoring\/wall\.ts$/},async args=>{let source=await readFile(args.path,"utf8");const before='import { ifcReal } from "../../🚪️io/step.ts";';if(source.split(before).length!==2)throw Error("overlay source drift");return {contents:source.replace(before,'import { ifcReal, ifcNumber } from "../../🚪️io/step.ts";')+extra,loader:"ts",resolveDir:dirname(args.path)};});}});
