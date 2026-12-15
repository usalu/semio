import{createNativeStorageJournalProjectionV1,nativeStorageStateV1,nativeStorageEventV1,nativeStorageUsedBytesV1,parseNativeStorageJournalLineV1}from"/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📜️journal/🟦️.ts";
import{readFileSync}from"node:fs";
const[orig,fixed]=process.argv.slice(2),root="/Users/ueli/Documents/semio/.cache/b/n/m",cap=Number(process.argv[4]??4*1024**3);
let st=nativeStorageStateV1(),peak=0;for(const l of readFileSync(orig,"utf8").slice(0,-1).split("\n")){st=nativeStorageEventV1(st,JSON.parse(l),cap);peak=Math.max(peak,nativeStorageUsedBytesV1(st));}
const after=createNativeStorageJournalProjectionV1().project({version:1,text:readFileSync(fixed,"utf8"),root,capacityBytes:cap},()=>{});
const sum=(s:any)=>({sequence:s.sequence,allocations:s.allocations.length,charged:nativeStorageUsedBytesV1(s)});
console.log("before(absolute)",sum(st),"peak",peak);console.log("after(relative)",sum(after));
console.log("identical projection:",JSON.stringify(st)===JSON.stringify(after));
