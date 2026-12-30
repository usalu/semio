import {plugin} from "bun";
import {readFile} from "node:fs/promises";
import {dirname} from "node:path";
const opening=await readFile(new URL("./ifc-filling-thickness-shared.txt",import.meta.url),"utf8"),filling=await readFile(new URL("./ifc-filling-optimized.txt",import.meta.url),"utf8");
plugin({name:"filled-opening-overlay",setup(build){build.onLoad({filter:/🏗️authoring\/wall\.ts$/},async args=>{const source=await readFile(args.path,"utf8"),start=source.indexOf("export interface Ifc4x3WallOpening {");if(start<0)throw Error("overlay drift");return {contents:source.slice(0,start)+opening+"\n"+filling,loader:"ts",resolveDir:dirname(args.path)};});}});
