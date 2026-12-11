#!/usr/bin/env repo
import {lstat, readFile, realpath, rm} from "node:fs/promises";
import {join, resolve, sep} from "node:path";
import {snapshotBaseV1, snapshotMountsV1, snapshotTakeLaneV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🟦️.ts";

const root=resolve(import.meta.dirname,"../../../../../../..");
const lane="norm-release-fleet-probe", base=await snapshotBaseV1(root), folder=join(base,lane);
const digest="sha256:dc8f2de3d37c21bfb7da230513ecea3db2bb3dca088321f0e684ab38db5043a3";
const lease=await snapshotTakeLaneV1(base,lane);
try {
 if(lease.lane!==lane)throw Error("Probe lane is leased by another process");
 const receipt=JSON.parse(await readFile(join(base,lane+".receipt.json"),"utf8"));
 if(receipt.digest!==digest||receipt.liveRoot!==root||receipt.snapshotRoot!==folder||!(await lstat(folder)).isDirectory())throw Error("Probe lane identity changed");
 const used=join(base,".used",lane), physical=await realpath(folder), physicalUsed=await realpath(used).catch(()=>used);
 if(snapshotMountsV1().some(mount=>[folder,physical,used,physicalUsed].some(dir=>mount===dir||mount.startsWith(dir+sep))))throw Error("Probe lane contains a mount");
 if(process.argv.includes("--apply")){
  await rm(folder,{recursive:true});
  await rm(used,{recursive:true,force:true});
  for(const name of ["manifest.json","lane.json","receipt.json","execution.json"])await rm(join(base,lane+"."+name),{force:true});
  console.log("Retired own completed Play offload probe lane");
 }else console.log("Verified eligible probe lane "+folder);
}finally{lease.release();}
