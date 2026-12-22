import schema from "../../🧬️schema/🔣️.json" with {type:"json"};

type Category={processes:number;missingResident:number;residentKilobytes:number|null;overflow:boolean};
type Classification="managed"|"unmanaged"|"unknown";

/** 📊️ Aggregates one bounded process census without retaining process identities. */
export function pressureMemoryCensusV2(entries:ReadonlyMap<number,Readonly<{residentKilobytes?:number}>|undefined>,classify:(pid:number)=>Classification):Record<Classification,Category>|null{
 if(entries.size===0||entries.size>schema.definitions.PressureCheckpointPolicy.const.maximumCensusRows)return null;
 const empty=():Category=>({processes:0,missingResident:0,residentKilobytes:0,overflow:false});
 const result:Record<Classification,Category>={managed:empty(),unmanaged:empty(),unknown:empty()};
 for(const [pid,row] of entries){
  const category=result[classify(pid)],resident=row?.residentKilobytes;
  category.processes++;
  if(resident===undefined||!Number.isSafeInteger(resident)||resident<0){category.missingResident++;continue;}
  if(!category.overflow){
   const total=category.residentKilobytes!+resident;
   if(!Number.isSafeInteger(total)){category.overflow=true;category.residentKilobytes=null;}
   else category.residentKilobytes=total;
  }
 }
 for(const category of Object.values(result))if(category.processes>0&&category.missingResident===category.processes)category.residentKilobytes=null;
 return result;
}
