/** ⏳ Delays a repeat preparation offer only for a current hub-wide test-file hold. */
export function nextHeldPreparationProbeV1(outcome:unknown,now:number):number|undefined{
 if(typeof outcome!=="object"||outcome===null)return;
 const row=outcome as Record<string,unknown>;
 if(row.kind!=="local"||row.reason!=="no-idle-machine"||row.attempted!==true||typeof row.detail!=="string")return;
 const mark=/^test-file is held back from all workers at the hub until (\d{4}-\d{2}-\d{2}T\d{2}:\d{2}Z): /u.exec(row.detail)?.[1];
 if(!mark)return;
 const until=Date.parse(mark);
 if(!Number.isFinite(until)||until<=now||new Date(until).toISOString().slice(0,16)+"Z"!==mark)return;
 return Math.min(until,now+180_000);
}
