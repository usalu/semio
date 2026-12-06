/** 🧰 Verify the genuine disk owner and deferred handoff using the current physical host volume. */
import assert from "node:assert/strict";
import {readdirSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {admitBuildDiskV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/💽️disk/🟦️.ts";
import {judgeDiskV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🟦️.ts";
import {readDiskWatermarkStateV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts";
import {diskReliefScopeV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/📬️relief/🟦️.ts";
import {casRootV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🗃️store/🟦️.ts";
import {measureCasPartitionV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🌡️partition/🟦️.ts";
import {hostCapacityDirectoryV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import {hostWardenDirectoryV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";

const workspace=process.argv[2]!,root=casRootV1(),facts=measureCasPartitionV1(root);
const directory=hostCapacityDirectoryV1(),warden=hostWardenDirectoryV1(directory),active=readDiskWatermarkStateV1(warden);
const demand=judgeDiskV1(facts,64*1024**2);
if(facts===undefined||demand.action!=="collect-background"||active?.mode!=="enforce"||!active.enabled){
 console.log(JSON.stringify({exercised:false,verdict:demand.action,warden:active?.mode??null}));
 process.exit(2);
}
const scope=diskReliefScopeV1({workspace,root,facts});
assert.ok(scope);
const queue=join(warden,"disk-relief",scope);
const before=new Set(readdirSync(queue));
const started=performance.now(),lines:string[]=[];
const relief=await admitBuildDiskV1(process.env,{workspace,capacityDirectory:directory,expectedBytes:64*1024**2,write:line=>{lines.push(line);}});
const admitted=performance.now();
await relief();
const milliseconds=Math.round((performance.now()-admitted)*10)/10;
const events=readdirSync(queue).filter(name=>name.endsWith(".json")&&!before.has(name)).flatMap(name=>{
 try{return[JSON.parse(readFileSync(join(queue,name),"utf8"))];}catch{return[];}
}).filter(row=>row.scope===scope&&row.targetFreeBytes===demand.targetFreeBytes);
console.log(JSON.stringify({exercised:true,admissionMs:Math.round(admitted-started),deferredMs:milliseconds,physicalFreeBytes:facts.freeBytes,
 targetFreeBytes:demand.targetFreeBytes,ownedEvents:events.length,callerCollectorLines:lines.length,wardenPid:active.pid}));
assert.equal(events.length,1);
assert.deepEqual(lines,[]);
