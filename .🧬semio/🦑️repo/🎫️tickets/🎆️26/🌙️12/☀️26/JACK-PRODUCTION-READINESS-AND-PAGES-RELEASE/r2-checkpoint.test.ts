import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {Database} from "bun:sqlite";
import cases from "./r2-checkpoint-cases.json";
import {proveR2CheckpointV1,proveR2WatcherUnstartedV1} from "./r2-checkpoint-proof";
const h=(b:Uint8Array)=>createHash("sha256").update(b).digest("hex"),bytes=(s:string)=>Buffer.from(s);
for(const c of cases)test(c.case,()=>{
 const request=bytes("request"),publicationLog=bytes("publication"),publicationRecord=bytes("record"),target="/pages";
 const checkpoint=bytes(JSON.stringify({schema:"semio.jack.r2-delivery-checkpoint/v1",publicationRun:"run",publicationLogSha256:h(publicationLog),publicationRecordSha256:h(publicationRecord),cut:{},requestSha256:h(request),target,deliveryArgs:[]}));
 let deliveryLog="[jack-r2-delivery-checkpoint] "+h(checkpoint)+"\n";
 const input={checkpoint,deliveryLog,request,publicationLog,publicationRecord,target};
 if(c.case==="request")input.request=bytes("changed");if(c.case==="publication-log")input.publicationLog=bytes("changed");if(c.case==="publication-record")input.publicationRecord=bytes("changed");if(c.case==="target")input.target="/other";if(c.case==="marker")input.deliveryLog="";if(c.case==="duplicate-marker")input.deliveryLog+=deliveryLog;
 let valid=true;try{proveR2CheckpointV1(input)}catch{valid=false}
 const row=JSON.parse(checkpoint.toString()),markers=input.deliveryLog.split(/\r?\n/u).filter(x=>x.startsWith("[jack-r2-delivery-checkpoint] "));
 const db=new Database(":memory:"),oracle=db.query("select ? = ? and ? = ? and ? = ? and ? = ? and ? = 1 and ? = ? as ok").get(row.requestSha256,h(input.request),row.publicationLogSha256,h(input.publicationLog),row.publicationRecordSha256,h(input.publicationRecord),row.target,input.target,markers.length,markers[0]??"","[jack-r2-delivery-checkpoint] "+h(checkpoint)) as {ok:number};db.close();expect(Boolean(oracle.ok)).toBe(c.valid);expect(valid).toBe(c.valid);
});

for(const c of [{name:"unstarted",marker:false,child:false,valid:true},{name:"launch marker",marker:true,child:false,valid:false},{name:"recorded watcher",marker:false,child:true,valid:false}])test(c.name,()=>{
 const log=c.marker?"[jack-r2-watcher-launch] abc\n":"",children=c.child?[{id:"1",command:"watcher"}]:[{id:"2",command:"other"}];let valid=true;try{proveR2WatcherUnstartedV1(log,"watcher",children)}catch{valid=false}const db=new Database(":memory:"),oracle=db.query("select ? = 0 and ? = 0 as ok").get(Number(c.marker),children.filter(x=>x.command==="watcher").length) as {ok:number};db.close();expect(Boolean(oracle.ok)).toBe(c.valid);expect(valid).toBe(c.valid);
});
