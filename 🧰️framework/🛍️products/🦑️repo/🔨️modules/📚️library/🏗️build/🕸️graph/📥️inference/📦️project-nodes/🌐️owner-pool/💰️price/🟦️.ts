import{mkdirSync,readFileSync,renameSync,rmSync,writeFileSync}from"node:fs";
import{dirname}from"node:path";
import{OWNER_POOL_POLICY_V1 as P,ownerPoolChildMegabytesV1,ownerPoolFloorMegabytesV1}from"../🟦️.ts";

/** 🗃️ The last measured price of one child as the machine keeps it (see the schema definition `Price`). */
export type OwnerPoolPriceRecordV1=Readonly<{version:1;childMegabytes:number;samples:number;measuredMs:number}>;

const measuredOf=(values:readonly number[])=>values.filter(value=>Number.isFinite(value)&&value>0);

/** 💰️ The price the pool plans one more child with: once `priceSamplesMinimum` owners were finished (with the 75th percentile two of them may be giants without setting the price) the measured price alone; before that the larger of what the owners so far measured and the assumed price, which is the larger of `childMegabytesDefault` and the `remembered` one, but never more than `priceRoomShareBasisPoints` of the memory above the floor, so a machine too small to show the assumed price free still starts a child and measures. A machine that runs no child (`children` 0) and remembers a price of its own below the default plans its FIRST child with the larger of that price and what its owners so far measured (`own`; a child that is replaced after one owner is a first child again): at the default a machine that never shows so much room free never starts the child that would correct it. Every further child costs the assumed price until this pool measured, so one lucky average never starts many.
 * @see ../🧪️tests/💰️price/🟦️.ts */
export function ownerPoolPriceV1(input:Readonly<{samples:readonly number[];live?:readonly number[];remembered?:number;children?:number;totalMegabytes:number}>,policy:typeof P=P):Readonly<{megabytes:number;measured:boolean;own?:true}>{
 const live=input.live??[],measured=ownerPoolChildMegabytesV1(input.samples,live,policy);
 if(measuredOf(input.samples).length>=policy.priceSamplesMinimum)return{megabytes:measured,measured:true};
 const room=input.totalMegabytes-ownerPoolFloorMegabytesV1(input.totalMegabytes,policy),assumed=Math.min(Math.max(policy.childMegabytesDefault,input.remembered??0),Math.floor(room*policy.priceRoomShareBasisPoints/10000));
 const own=input.children===0&&input.remembered!==undefined?Math.max(input.remembered,measuredOf([...input.samples,...live]).length>0?measured:0):undefined;
 if(own!==undefined&&own<assumed)return{megabytes:own,measured:false,own:true};
 return{megabytes:Math.max(assumed,measuredOf([...input.samples,...live]).length>0?measured:0),measured:false};
}

/** 🧾️ What the machine keeps of the finished owners of a pool: their price, at most the hard limit of a child; `undefined` while there are fewer than `priceSamplesMinimum`.
 * @see ../🧪️tests/💰️price/🟦️.ts */
export function ownerPoolPriceRecordV1(input:Readonly<{samples:readonly number[];now:number;hardMegabytes:number}>,policy:typeof P=P):OwnerPoolPriceRecordV1|undefined{
 const samples=measuredOf(input.samples).length;
 return samples<policy.priceSamplesMinimum?undefined:{version:1,childMegabytes:Math.min(ownerPoolChildMegabytesV1(input.samples,[],policy),input.hardMegabytes),samples,measuredMs:input.now};
}

/** 🧠️ The price a kept record still says: `undefined` for another shape, a price that is no positive whole number or above the hard limit of a child, and a record older than `priceMaximumAgeMilliseconds` or from the future.
 * @see ../🧪️tests/💰️price/🟦️.ts */
export function ownerPoolRememberedMegabytesV1(input:Readonly<{record:unknown;now:number;hardMegabytes:number}>,policy:typeof P=P):number|undefined{
 const record=input.record as Partial<OwnerPoolPriceRecordV1>|null|undefined,megabytes=record?.childMegabytes,age=input.now-(record?.measuredMs??NaN);
 return record?.version===1&&Number.isInteger(megabytes)&&megabytes!>0&&megabytes!<=input.hardMegabytes&&Number.isInteger(record.samples)&&record.samples!>=policy.priceSamplesMinimum&&age>=0&&age<=policy.priceMaximumAgeMilliseconds?megabytes:undefined;
}

/** 📖️ The remembered price of the machine, `undefined` when there is no readable record. */
export function readOwnerPoolPriceV1(input:Readonly<{file:string;now:number;hardMegabytes:number}>,policy:typeof P=P):number|undefined{
 try{return ownerPoolRememberedMegabytesV1({record:JSON.parse(readFileSync(input.file,"utf8")),now:input.now,hardMegabytes:input.hardMegabytes},policy);}catch{return undefined;}
}

/** 📝️ Keeps the record (a temporary file and a rename); never throws, a machine that cannot write it starts with the default. */
export function writeOwnerPoolPriceV1(file:string,record:OwnerPoolPriceRecordV1):void{
 const temporary=`${file}.${process.pid}.tmp`;
 try{mkdirSync(dirname(file),{recursive:true});writeFileSync(temporary,JSON.stringify(record));renameSync(temporary,file);}catch{try{rmSync(temporary,{force:true});}catch{}}
}
