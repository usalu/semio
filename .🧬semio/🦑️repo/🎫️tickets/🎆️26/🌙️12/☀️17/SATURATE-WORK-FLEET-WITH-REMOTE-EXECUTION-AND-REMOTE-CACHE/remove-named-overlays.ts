/** 🧹️ Removes the named stage overlays of one overlay base the way the lane store retires them: under the overlay's writer lock, then the folder, its sync manifest, its set-aside folder and the lock. A held lock or a mounted overlay stays. Usage: bun remove-named-overlays.ts <base> <name>... */
import {existsSync,realpathSync,rmSync,renameSync,statfsSync} from "node:fs";
import {join} from "node:path";
import {preparePersistentPhysicalLockV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {snapshotMountsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🪨️lane-store/🟦️.ts";

const [base,...names]=process.argv.slice(2),free=()=>{const disk=statfsSync(base!);return (disk.bavail*disk.bsize/2**30).toFixed(1);};
console.log("free GiB before",free());
for(const name of names){
 const overlay=join(base!,name),retired=join(base!,"."+name+".retired");
 if(existsSync(retired)){rmSync(retired,{recursive:true,force:true});rmSync(overlay+".sync.json",{force:true});rmSync(overlay+".real",{recursive:true,force:true});rmSync(overlay+".lock",{force:true});console.log(name,"leftover removed, free GiB",free());continue;}
 if(!/^st-[A-Za-z0-9._-]+-[0-9a-f]{6}$/u.test(name)||!existsSync(overlay)){console.log(name,"absent");continue;}
 const writer=preparePersistentPhysicalLockV1(overlay+".lock");let gone=false;
 try{
  if(!writer.tryLock("exclusive")){console.log(name,"kept: lock held");continue;}
  writer.verify();
  const real=realpathSync(overlay);
  if(snapshotMountsV1().some(mount=>mount===real||mount.startsWith(real+"/"))){console.log(name,"kept: mounted");continue;}
  renameSync(overlay,retired);rmSync(retired,{recursive:true,force:true});
  rmSync(overlay+".sync.json",{force:true});rmSync(overlay+".real",{recursive:true,force:true});
  gone=true;console.log(name,"removed, free GiB",free());
 }finally{writer.close();}
 if(gone)rmSync(overlay+".lock",{force:true});
}
