import type {RemoteCacheDropReasonV1} from "../🧹️collector/🟦️.ts";

/** 🧾️ The retention ledger of one cache server: what was put and what was dropped, per hour, so the status can say how much of the last day's puts is still there (the number that exposes a cache that forgets what it is given).
 * @see ../🧹️collector/🟦️.ts */
export type RemoteCacheLedgerOptionsV1=Readonly<{clock:()=>number;windowMilliseconds?:number;keepHours?:number}>;

/** 🗑️ One recorded drop: when, which entry, why, who put it, how old it was and when it was last read (both `null` when unknown). */
export type RemoteCacheDropRowV1=Readonly<{version:1;kind:"drop";atMs:number;key:string;reason:RemoteCacheDropReasonV1;origin:string|null;ageMs:number|null;lastReadMs:number|null;bytes:number}>;

/** 📊️ What `repo remote-cache status` shows: the puts of the window, how many of those entries are still stored, the drops by reason, the median age at drop, the measured put volume and the bytes the retention target needs. */
export type RemoteCacheRetentionStatusV1=Readonly<{windowSeconds:number;puts:number;putBytes:number;present:number;presentShare:number|null;drops:Readonly<Record<RemoteCacheDropReasonV1,number>>;medianAgeMilliseconds:number|null;minimumAgeSeconds:number;bytesPerHour:number;targetHours:number;needBytes:number;boundBytes:number|null;fundedHours:number|null;fundedBelowMinimum:boolean}>;

type HourV1={puts:number;ended:number;bytes:number;drops:Record<RemoteCacheDropReasonV1,number>;ages:Record<string,number>};
const HOUR=3600000,MINUTE=60000,REASONS:readonly RemoteCacheDropReasonV1[]=["dangling","stale","age","budget","ended-output"];
const emptyHour=():HourV1=>({puts:0,ended:0,bytes:0,drops:{dangling:0,stale:0,age:0,budget:0,"ended-output":0},ages:{}});

/** 🧾️ Counts puts, put bytes and drops in hour buckets of an injected clock and keeps the age at drop as a histogram of minutes, so the median is exact to the minute (ended output is left out of it: it would hide the age at which the cache forgets what it should keep) and the state stays small however many entries pass through. */
export class RemoteCacheLedgerV1{
 private readonly hours=new Map<number,HourV1>();
 private readonly options:RemoteCacheLedgerOptionsV1;
 constructor(options:RemoteCacheLedgerOptionsV1){this.options=options;}
 private bucket(at:number):HourV1{
  const hour=Math.floor(at/HOUR);let row=this.hours.get(hour);
  if(row===undefined){row=emptyHour();this.hours.set(hour,row);const keep=this.options.keepHours??72;for(const old of this.hours.keys())if(old<hour-keep)this.hours.delete(old);}
  return row;
 }

 /** 📥️ Counts one entry put. */
 put():void{this.bucket(this.options.clock()).puts++;}

 /** 📦️ Counts bytes of blobs newly stored. */
 volume(bytes:number):void{this.bucket(this.options.clock()).bytes+=bytes;}

 /** 🗑️ Counts one drop and returns its row for the bounded drop log. */
 drop(input:Readonly<{key:string;reason:RemoteCacheDropReasonV1;origin?:string|undefined;storedAt?:number|undefined;accessed?:number|undefined;bytes:number}>):RemoteCacheDropRowV1{
  const now=this.options.clock(),row=this.bucket(now),age=input.storedAt===undefined?null:Math.max(0,now-input.storedAt);
  row.drops[input.reason]++;
  if(input.reason==="ended-output"&&input.storedAt!==undefined){const put=this.hours.get(Math.floor(input.storedAt/HOUR));if(put!==undefined&&put.ended<put.puts)put.ended++;}
  if(age!==null&&input.reason!=="ended-output"){const minute=String(Math.floor(age/MINUTE));row.ages[minute]=(row.ages[minute]??0)+1;}
  return {version:1,kind:"drop",atMs:now,key:input.key,reason:input.reason,origin:input.origin??null,ageMs:age,lastReadMs:input.accessed===undefined?null:Math.max(0,now-input.accessed),bytes:input.bytes};
 }

 /** 📈️ The status of the window: `present` is the number of stored entries put within it, and `presentShare` its share of the puts that were to stay (puts dropped as ended output are left out); the retention numbers are the arguments. */
 status(input:Readonly<{present:number;minimumAgeSeconds:number;targetHours:number;boundBytes:number|null}>):RemoteCacheRetentionStatusV1{
  const now=this.options.clock(),window=this.options.windowMilliseconds??24*HOUR,first=Math.floor((now-window)/HOUR),drops:Record<RemoteCacheDropReasonV1,number>={dangling:0,stale:0,age:0,budget:0,"ended-output":0},ages=new Map<number,number>();
  let puts=0,ended=0,bytes=0,hours=0;
  for(const[hour,row]of this.hours){
   if(hour<first)continue;
   puts+=row.puts;ended+=row.ended;bytes+=row.bytes;hours++;
   for(const reason of REASONS)drops[reason]+=row.drops[reason];
   for(const[minute,count]of Object.entries(row.ages))ages.set(Number(minute),(ages.get(Number(minute))??0)+count);
  }
  const bytesPerHour=hours===0?0:Math.ceil(bytes/hours),needBytes=bytesPerHour*input.targetHours,fundedHours=input.boundBytes===null||bytesPerHour===0?null:Math.floor(input.boundBytes/bytesPerHour);
  return {windowSeconds:Math.floor(window/1000),puts,putBytes:bytes,present:input.present,presentShare:puts===ended?null:Math.min(1,input.present/(puts-ended)),drops,medianAgeMilliseconds:medianMinutesV1(ages),minimumAgeSeconds:input.minimumAgeSeconds,bytesPerHour,targetHours:input.targetHours,needBytes,boundBytes:input.boundBytes,fundedHours,fundedBelowMinimum:fundedHours!==null&&fundedHours*3600<input.minimumAgeSeconds};
 }

 /** 💾️ The state to persist. */
 snapshot():Readonly<{version:1;hours:Readonly<Record<string,HourV1>>}>{return {version:1,hours:Object.fromEntries([...this.hours].map(([hour,row])=>[String(hour),row]))};}

 /** 📂️ Restores a persisted state; anything malformed is ignored. */
 restore(value:unknown):void{
  const rows=(value as {version?:unknown;hours?:Record<string,HourV1>}|null)?.hours;
  if((value as {version?:unknown}|null)?.version!==1||rows===null||typeof rows!=="object")return;
  for(const[hour,row]of Object.entries(rows)){
   if(!Number.isInteger(Number(hour))||typeof row?.puts!=="number"||typeof row.bytes!=="number")continue;
   const next=emptyHour();next.puts=row.puts;next.ended=Number(row.ended??0);next.bytes=row.bytes;
   for(const reason of REASONS)next.drops[reason]=Number(row.drops?.[reason]??0);
   for(const[minute,count]of Object.entries(row.ages??{}))if(Number.isInteger(Number(minute)))next.ages[minute]=Number(count);
   this.hours.set(Number(hour),next);
  }
 }
}

/** 🧮️ The median of a histogram of minutes as milliseconds (the lower middle for an even count), `null` for an empty one. */
export function medianMinutesV1(ages:ReadonlyMap<number,number>):number|null{
 let total=0;for(const count of ages.values())total+=count;
 if(total===0)return null;
 const target=Math.ceil(total/2);let seen=0;
 for(const minute of [...ages.keys()].sort((left,right)=>left-right)){seen+=ages.get(minute)!;if(seen>=target)return minute*MINUTE;}
 return null;
}

/** 📐️ The blob bound that funds a retention target: the larger of the share and the measured need, never more than the room the host store can give, never less than the floor; `fundedHours` is how long the put volume stays in it. */
export function retentionBoundV1(input:Readonly<{shareBytes:number;needBytes:number;roomBytes:number;floorBytes:number;bytesPerHour:number}>):Readonly<{boundBytes:number;fundedHours:number|null}>{
 const boundBytes=Math.min(Math.max(input.shareBytes,input.needBytes),Math.max(input.floorBytes,input.roomBytes));
 return {boundBytes,fundedHours:input.bytesPerHour===0?null:Math.floor(boundBytes/input.bytesPerHour)};
}
