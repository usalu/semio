import {verifyV1,requireReplicaShapeV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
const report=await verifyV1({worktree:"C:/semio",storeRoot:"S:\\",originId:"g1-m05",groupId:"g1"},undefined,()=>{});
const kinds:Record<string,number>={};for(const item of report.drift)kinds[item.kind]=(kinds[item.kind]??0)+1;
console.log(JSON.stringify({ok:report.ok,checked:report.checked,total:report.total,truncated:report.truncated,firstThousandKinds:kinds}));
for(const [i,item] of report.drift.entries()){if(item.expected!==undefined&&typeof item.expected!=="string"||item.actual!==undefined&&typeof item.actual!=="string"){console.log("NONSTRING",i,JSON.stringify(item).slice(0,300));break;}}
try{requireReplicaShapeV1("VerifyReport",report,"x");console.log("shape ok");}catch(error){console.log(String(error).slice(0,300));const bad=report.drift[6];console.log(JSON.stringify(report.drift.slice(5,9)));console.log(JSON.stringify(bad),typeof bad?.expected,Object.keys(bad??{}));}
