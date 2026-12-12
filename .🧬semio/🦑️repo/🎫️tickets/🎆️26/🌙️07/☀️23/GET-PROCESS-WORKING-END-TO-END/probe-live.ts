import {lanePathsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";
import {readdirSync,readFileSync} from "node:fs";
import {join} from "node:path";
const root="/Users/ueli/Library/Caches/semio/state/3f08bbea/b/r/m/u";
for(const id of ["p2da4be","q3049af","p991095"]){const p=lanePathsV1(root,id);console.log(id,p.live);try{for(const n of readdirSync(p.live))console.log(" ",n,readFileSync(join(p.live,n),"utf8").slice(0,300));}catch(e){console.log("  none")}}
