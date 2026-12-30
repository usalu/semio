import {plugin} from "bun";
import {readFile} from "node:fs/promises";
import {dirname} from "node:path";
import {applySlabUnitClosure} from "./ifc-slab-unit-closure-overlay.ts";
plugin({name:"slab-unit-closure-candidate",setup(build){build.onLoad({filter:/ifc-slab-opening\.ts$/},async args=>{const source=await readFile(args.path,"utf8"),fragment=await readFile(new URL("./ifc-slab-unit-closure-fragment.txt",import.meta.url),"utf8");return {contents:applySlabUnitClosure(source,fragment),loader:"ts",resolveDir:dirname(args.path)};});}});
