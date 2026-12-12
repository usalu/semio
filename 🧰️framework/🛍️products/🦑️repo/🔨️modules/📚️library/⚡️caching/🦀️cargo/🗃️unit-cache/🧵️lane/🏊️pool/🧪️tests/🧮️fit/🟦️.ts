/** 🧮️ Contract: a build whose learned need exceeds what a lane can ever hold is refused before it starts; one that needs more than the lane has free moves to an emptier lane; a failed lane run teaches the next projection even above the image-share ceiling.
 * @see ../../📍️placement/🧬️schema/🔣️.json
 * @see ../../📍️placement/🧪️tests/🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {openDiskReservationV1} from "../../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/💽️disk-reservations/🟦️.ts";
import {laneLearnedBytesV1,requireLaneFitV1} from "../../🟦️.ts";

const GIB=1024**3,base={id:"q1",crates:["semio-hub"],capacityBytes:32*GIB};
test("fit: refuses an oversize build, moves a build that lacks room, starts one that fits or has no history",()=>{
 expect(()=>requireLaneFitV1({...base,learnedBytes:40*GIB,freeBytes:13*GIB,fresh:false})).toThrow(/semio-hub/u);
 expect(()=>requireLaneFitV1({...base,learnedBytes:20*GIB,freeBytes:5*GIB,fresh:false})).toThrow(expect.objectContaining({code:"ENOSPC"}));
 expect(()=>requireLaneFitV1({...base,learnedBytes:20*GIB,freeBytes:5*GIB,fresh:true})).not.toThrow();
 expect(()=>requireLaneFitV1({...base,learnedBytes:10*GIB,freeBytes:12*GIB,fresh:false})).not.toThrow();
 expect(()=>requireLaneFitV1({...base,learnedBytes:0,freeBytes:0,fresh:false})).not.toThrow();
});
test("learning: a lane run that grew 31.3 GiB projects 31.3 GiB next time, not the image-share ceiling",()=>{
 const directory=mkdtempSync(join(tmpdir(),"lane-fit-")),environment={SEMIO_MACHINE_STATE_DIRECTORY:directory};
 try{
  const key="lane|ws|crates",row=openDiskReservationV1(join(directory,"c"),{operation:"lane",image:"rust/q1",key,expectedBytes:4*GIB,imageCapacityBytes:32*GIB,usedBytes:0,nowMs:Date.now()});
  row.release(0,Math.round(31.3*GIB));
  const learned=projectedBytes(join(directory,"c"),key);
  expect(learned).toBeGreaterThan(31*GIB);
 }finally{rmSync(directory,{recursive:true,force:true});}
 expect(laneLearnedBytesV1("ws","none",{SEMIO_MACHINE_STATE_DIRECTORY:"/nonexistent"})).toBe(0);
});
import {projectedDiskBytesV1} from "../../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/💽️disk-reservations/🟦️.ts";
const projectedBytes=(directory:string,key:string)=>projectedDiskBytesV1(directory,{key,expectedBytes:0});
