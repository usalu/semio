import {createHash} from "node:crypto";
import type {FleetAttestationInputV1,FleetAttestationV1} from "../../../../../🤝️shared-worktree/🩺️attest/🟦️.ts";

export type FleetAttestationFrameV1=Readonly<{type:"attestation-origins";origins:readonly string[]}|{type:"attestation";origin:string;document:string;digest:string;older:boolean}|{type:"attestations-complete";complete:boolean}>;
type Observed<T>=Readonly<{store:string;value:T}>;

function ownResult<T>(input:Promise<Observed<T>|undefined>,store:string,signal?:AbortSignal):Promise<T|undefined>{
 const observed=input.then(row=>row?.store===store?row.value:undefined);
 if(signal===undefined)return observed;
 if(signal.aborted)return Promise.resolve(undefined);
 return new Promise(resolve=>{
  const abort=()=>resolve(undefined);
  signal.addEventListener("abort",abort,{once:true});
  void observed.then(value=>{signal.removeEventListener("abort",abort);resolve(signal.aborted?undefined:value);});
 });
}

/** 🩺️ Shares one closed native publication within an invocation and its observed store. */
export function shareFleetAttestationsV1(){
 const origins=Promise.withResolvers<Observed<readonly string[]>|undefined>();
 const records=Promise.withResolvers<Observed<Readonly<Record<string,FleetAttestationV1>>>|undefined>();
 let store:string|undefined,listed:ReadonlySet<string>|undefined,valid=true,sealed=false;
 const observed=new Map<string,FleetAttestationV1>();
 const close=()=>{sealed=true;origins.resolve(undefined);records.resolve(undefined);observed.clear();};
 return {
  read:(store:string,signal?:AbortSignal):FleetAttestationInputV1=>({origins:ownResult(origins.promise,store,signal),records:ownResult(records.promise,store,signal)}),
  publish:(source:string,frame:FleetAttestationFrameV1):void=>{
   if(sealed)return;
   if(frame.type==="attestation-origins"){
    if(listed!==undefined){close();return;}
    store=source;listed=new Set(frame.origins);
    origins.resolve({store:source,value:Object.freeze([...frame.origins])});
   }else if(source!==store||listed===undefined){close();}
   else if(frame.type==="attestations-complete"){
    if(valid&&frame.complete){
     const ordered=[...listed].flatMap(origin=>{const row=observed.get(origin);return row===undefined?[]:[[origin,row] as const];});
     records.resolve({store:source,value:Object.freeze(Object.fromEntries(ordered))});
    }
    close();
   }else if(valid){
    try{
     if(!listed.has(frame.origin)||observed.has(frame.origin)||createHash("sha256").update(frame.document).digest("hex")!==frame.digest){valid=false;return;}
     const row: FleetAttestationV1=JSON.parse(frame.document);
     if(row.originId!==frame.origin){valid=false;return;}
     observed.set(frame.origin,Object.freeze(frame.older?{...row,legacy:true}:row));
    }catch{valid=false;}
   }
  },
  close,
 };
}
