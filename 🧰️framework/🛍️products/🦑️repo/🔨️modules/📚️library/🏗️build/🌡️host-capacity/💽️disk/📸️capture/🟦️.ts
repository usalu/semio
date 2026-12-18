import {DISK_WATERMARK_POLICY_V1,diskFactsInodeMarksV1,resolveDiskWatermarksV1,type DiskWatermarkFactsV1} from "../../🧹️disk-watermark/🟦️.ts";
import {createDiskWatermarkOverrideReaderV1,measureDiskPartitionFactsV1} from "../../🧹️disk-watermark/🔌️real/🟦️.ts";

/** 🧮️ Budgets staged and in-flight snapshot bytes against both volumes and the enforcing host watermark. */
export function createSnapshotDiskGuardV1(workspace:string,base:string,refuse:(kind:"volume-unreadable"|"hard-watermark",path?:string)=>never,ports:Readonly<{measure?:(path:string)=>DiskWatermarkFactsV1|undefined;now?:()=>number;hostHard?:()=>boolean}>={}):(copiedBytes:number,pendingBytes:number)=>void{
 const override=createDiskWatermarkOverrideReaderV1({workspace}),policy=DISK_WATERMARK_POLICY_V1,{measure=measureDiskPartitionFactsV1,now=Date.now,hostHard}=ports,paths=[...new Set([workspace,base])];
 let reading:Readonly<{at:number;copied:number;headroom:number;filesAvailable:boolean}>|undefined;
 const volume=(path:string)=>{const facts=measure(path);if(!facts)return refuse("volume-unreadable",path);const marks=resolveDiskWatermarksV1({platform:process.platform,totalBytes:facts.totalBytes,override:override().value}),inodes=diskFactsInodeMarksV1(facts,policy);return{headroom:facts.freeBytes-marks.hardBytes,filesAvailable:inodes===undefined||facts.freeFiles!>=inodes.hardFiles};};
 return(copiedBytes,pendingBytes)=>{const at=now();if(!reading||at-reading.at>=policy.admission.pollMilliseconds||copiedBytes-reading.copied>=policy.usefulBytes||copiedBytes-reading.copied+pendingBytes>reading.headroom){if(hostHard?.())return refuse("hard-watermark");const volumes=paths.map(volume);reading={at,copied:copiedBytes,headroom:Math.min(...volumes.map(row=>row.headroom)),filesAvailable:volumes.every(row=>row.filesAvailable)};}if(!reading.filesAvailable||copiedBytes-reading.copied+pendingBytes>reading.headroom)return refuse("hard-watermark");};
}
