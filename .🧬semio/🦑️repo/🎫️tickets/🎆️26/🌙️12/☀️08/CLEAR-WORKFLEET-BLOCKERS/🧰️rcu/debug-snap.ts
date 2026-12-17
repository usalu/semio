import {mkdtempSync,mkdirSync,utimesSync,existsSync,readdirSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
const W="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";
const ls=await import(W+"📸️snapshot/🪨️lane-store/🟦️.ts");
const root=mkdtempSync(join(tmpdir(),"dbg-")),environment={SEMIO_LAND_CACHE:root,SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT:root},base=await ls.snapshotBaseV1(root,environment),at=Date.now(),old=new Date(at-3600_000);
for(const n of ["main","idle","held"]){const d=join(base,n);mkdirSync(d,{recursive:true});utimesSync(d,old,old);}
const held=await ls.snapshotTakeLaneV1(base,"held");
console.log("kind",ls.snapshotBackingKindV1(base,root,{hosted:[]}));
const gone=await ls.snapshotPruneBackingV1(base,root,at,{targetAvailableBytes:10,quietMs:600000,availableBytes:()=>existsSync(join(base,"idle"))?9:10},{hosted:[]});
console.log("gone",gone,readdirSync(base));held.release();
import {lstatSync,statSync} from "node:fs";
console.log(base,lstatSync(base).isDirectory(),lstatSync(base).isSymbolicLink(),statSync(root).isDirectory(),statSync(base).dev,statSync(root).dev);
