import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
const root="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/⚖️availability",source=root+"/🟦️.ts",original=readFileSync(source,"utf8"),start=original.indexOf("const usedOfV1="),end=original.indexOf("/** ⏳️ Names how long a stale-figure");
if(start<0||end<0)throw Error("missing used-byte functions");
const prefix=`import {execFile,spawnSync} from "node:child_process";
import {realpathSync} from "node:fs";
import {nativeImageInformationV1} from "../../📥️information/🟦️.ts";
import diskInfoSchema from "../🧬️schema/🔣️.json" with {type:"json"};
const diskInfo=diskInfoSchema.definitions.DiskInfo.const;
type ImageInformationRunV1=(program:string,args:readonly string[])=>string|undefined;
const runImageInformationV1:ImageInformationRunV1=(program,args)=>{
 const row=spawnSync(program,[...args],{windowsHide:true,encoding:"utf8",timeout:10000,env:{PATH:"/usr/bin:/bin:/usr/sbin:/sbin",LANG:"C",LC_ALL:"C"}});
 return row.status===0?row.stdout:undefined;
};
`;
mkdirSync(root+"/📏️usage",{recursive:true});writeFileSync(root+"/📏️usage/🟦️.ts",prefix+original.slice(start,end));
const revised=(original.slice(0,start)+'export {nativeImageVolumeUsedBytesSyncV1,nativeImageVolumeUsedBytesV1} from "./📏️usage/🟦️.ts";\n'+original.slice(end)).replace('import{execFile,spawnSync}from"node:child_process";','import{spawnSync}from"node:child_process";').replace('import{realpathSync}from"node:fs";\n',"");writeFileSync(source,revised);
const slack="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🖼️image-slack/🟦️.ts",before=readFileSync(slack,"utf8"),after=before.replace("🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/⚖️availability/🟦️.ts","🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/⚖️availability/📏️usage/🟦️.ts");if(before===after)throw Error("missing slack import");writeFileSync(slack,after);
