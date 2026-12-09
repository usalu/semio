import{lstatSync,readFileSync}from"node:fs";
import{basename,join,resolve,sep}from"node:path";
import{readLaneV1}from"../../../../../../🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";
import{removeIdleLaneV1}from"../../../../../../🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts";
import{UNIT_CACHE_POLICY_V1}from"../../../../../../🦀️cargo/🗃️unit-cache/🔏️key/🟦️.ts";
import{holdProfileCompilersV1,profileLivePortV1,unitProfilesV1}from"../../../../../../🦀️cargo/🗃️unit-cache/🧹️gc/🧱️units/🟦️.ts";
import{tryLockSessionObservedV1}from"../../../../../../🦀️cargo/🗃️unit-cache/🧹️gc/🌱️incremental/🟦️.ts";

/** 🎯️ Retires exactly one proved idle lane while its compiler locks remain held. */
export type ProductLaneRetirementReasonV1="image-lease"|"identity"|"live"|"compiler-unresolved"|"compiler-lock"|"lane-claim-or-live"|"retention-conflict";
export function retireExactLaneV1(ports:Readonly<{valid:()=>boolean;live:()=>boolean;lock:()=>"held"|"unsupported"|Readonly<{release():void}>;remove:()=>boolean;reason?:(reason:ProductLaneRetirementReasonV1)=>void}>):"removed"|"held"|"refused"{
 if(!ports.valid()){ports.reason?.("identity");return"refused";}if(ports.live()){ports.reason?.("live");return"held";}const lock=ports.lock();if(lock==="unsupported"){ports.reason?.("compiler-unresolved");return"refused";}if(lock==="held"){ports.reason?.("compiler-lock");return"held";}try{if(ports.remove())return"removed";ports.reason?.("lane-claim-or-live");return"held";}finally{lock.release();}
}
/** 🧾️ Accepts only an existing home-image product lane whose immutable product key names it. */
export function validRetirementLaneV1(store:string,id:string):boolean{
 try{const root=join(store,"u"),base=join(root,"l",id),parent=lstatSync(join(root,"l")),entry=lstatSync(base),recordFile=lstatSync(join(base,"lane.json")),record=readLaneV1(root,id),file=join(base,"product.json"),metadata=lstatSync(file),data=JSON.parse(readFileSync(file,"utf8"));return /^[a-z0-9]{1,12}$/u.test(id)&&!UNIT_CACHE_POLICY_V1.pool.reserved.includes(id)&&entry.isDirectory()&&!entry.isSymbolicLink()&&entry.dev===parent.dev&&recordFile.isFile()&&!recordFile.isSymbolicLink()&&recordFile.nlink===1&&recordFile.size<=2048&&metadata.isFile()&&!metadata.isSymbolicLink()&&metadata.nlink===1&&metadata.size<=2048&&record?.version===1&&record.id===id&&data.version===1&&typeof data.key==="string"&&/^[a-f0-9]{64}$/u.test(data.key)&&id===UNIT_CACHE_POLICY_V1.pool.product.prefix+data.key.slice(0,UNIT_CACHE_POLICY_V1.pool.product.digestDigits);}catch{return false;}
}
/** 🛡️ Keeps all known Cargo profile locks through the existing retention-aware lane removal. */
export function retireRepositoryProductLaneV1(store:string,id:string,check:()=>void,report?:(reason:ProductLaneRetirementReasonV1,detail?:string)=>void):"removed"|"held"|"refused"{
 const base=resolve(store,"u","l",id),prefix=base+sep,profiles=unitProfilesV1(store).filter(row=>row.profileDirectory.startsWith(prefix)),live=profileLivePortV1(store);
 let retention=false,detail:string|undefined;return retireExactLaneV1({reason:reason=>report?.(reason==="lane-claim-or-live"&&retention?"retention-conflict":reason,reason==="compiler-lock"||reason==="compiler-unresolved"||retention?detail:undefined),valid:()=>validRetirementLaneV1(store,id)&&profiles.length>0,live:()=>profiles.some(live),lock:()=>{const held:Array<{release():void}>=[];let unknown=false;for(const profile of profiles){let acquired=0;const lock=holdProfileCompilersV1(profile,path=>{const result=tryLockSessionObservedV1(path,value=>{detail=basename(path)+":"+value;});if(result==="unsupported")unknown=true;if(typeof result==="object")acquired++;return result==="unsupported"?"held":result;});if(lock==="held"||acquired===0){if(lock!=="held")lock.release();for(const item of held.reverse())item.release();return unknown||acquired===0&&lock!=="held"?"unsupported":"held";}held.push(lock);}return{release:()=>{for(const item of held.reverse())item.release();}};},remove:()=>{check();return removeIdleLaneV1(join(store,"u"),id,Date.now(),kind=>{if(kind==="retentionConflict")retention=true;},error=>{detail=String((error as Error)?.message??error).slice(0,480);});}});
}
