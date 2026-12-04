import {readdirSync,readFileSync,statSync} from "node:fs";
import {join,relative} from "node:path";
import {debugProbesOfV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🐞️probes/🟦️.ts";
const stage=process.argv[2]!,tree=join(stage,"tree"),cache=new Map<string,boolean>();let hits=0,files=0;
const walk=(d:string):string[]=>readdirSync(d).flatMap(n=>{const p=join(d,n);return statSync(p).isDirectory()?walk(p):[p];});
for(const f of walk(tree)){const rel=relative(tree,f);files++;for(const h of debugProbesOfV1(rel,readFileSync(f,"utf8"),{root:"/Users/ueli/Documents/semio",cache})){hits++;console.log("HIT",h.file.slice(-70),h.line,h.rule,h.item);}}
console.log("files",files,"hits",hits);
