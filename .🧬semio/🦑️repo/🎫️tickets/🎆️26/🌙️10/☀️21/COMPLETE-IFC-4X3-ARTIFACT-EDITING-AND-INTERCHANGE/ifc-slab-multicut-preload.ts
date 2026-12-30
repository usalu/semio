import {plugin} from "bun";
import {readFile} from "node:fs/promises";
import {dirname} from "node:path";
import {applySlabMulticut} from "./ifc-slab-multicut-overlay.ts";
plugin({name:"slab-multicut-candidate",setup(build){build.onLoad({filter:/ifc-slab-rectangular-cut\.ts$/},async args=>({contents:applySlabMulticut(await readFile(args.path,"utf8"),await readFile(new URL("./ifc-slab-multicut-admission.txt",import.meta.url),"utf8")),loader:"ts",resolveDir:dirname(args.path)}));}});
