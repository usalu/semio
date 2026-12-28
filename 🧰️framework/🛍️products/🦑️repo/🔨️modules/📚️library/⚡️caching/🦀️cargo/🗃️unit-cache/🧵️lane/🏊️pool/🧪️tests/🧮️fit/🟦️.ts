/** 🧮️ Contract: a failed lane run teaches the next projection of the disk ledger even above the image-share ceiling. */
import {expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {openDiskReservationV1,projectedDiskBytesV1} from "../../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/💽️disk-reservations/🟦️.ts";

const GIB=1024**3;
test("learning: a lane run that grew 31.3 GiB projects 31.3 GiB next time, not the image-share ceiling",()=>{
 const directory=mkdtempSync(join(tmpdir(),"lane-fit-")),key="lane|ws|crates";
 try{
  const row=openDiskReservationV1(join(directory,"c"),{operation:"lane",image:"rust/q1",key,expectedBytes:4*GIB,imageCapacityBytes:32*GIB,usedBytes:0,nowMs:Date.now()});
  row.release(0,Math.round(31.3*GIB));
  expect(projectedDiskBytesV1(join(directory,"c"),{key,expectedBytes:0})).toBeGreaterThan(31*GIB);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
