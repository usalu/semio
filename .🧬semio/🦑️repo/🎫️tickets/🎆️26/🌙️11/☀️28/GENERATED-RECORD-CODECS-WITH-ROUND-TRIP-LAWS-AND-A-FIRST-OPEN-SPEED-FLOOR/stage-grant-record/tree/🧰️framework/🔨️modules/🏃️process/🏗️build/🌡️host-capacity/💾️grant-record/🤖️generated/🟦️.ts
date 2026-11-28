/** 🤖️ Generated from the declaration `GrantRecord` of `../../🧬️schema/🔣️.json` by the persisted-record generator: the writer and the reader of the record `grant` (Capacity grant / Kapazitätszusage). Do not edit; regenerate with `repo tools exec --light bun -- 🧰️framework/🔨️modules/🧬️schema/💾️persistence/🏭️generate/🟦️.ts 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json GrantRecord 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/💾️grant-record/🤖️generated/🟦️.ts`.
 * @see ../../🧬️schema/🔣️.json
 * @see ../../../../../🧬️schema/💾️persistence/🟦️.ts */
import {join} from "node:path";
import {persistedRecordKeyRefusalV1,persistedRecordRefusalV1,type PersistedRecordPortsV1,type PersistedRecordReadV1} from "../../../../../🧬️schema/💾️persistence/🟦️.ts";

/** 🧬️ `Grant` of the schema. */
export type GrantRecordGrantV1=Readonly<{id:string;operation:string;jobs:number;cpu:number;reservedMegabytes:number;admittedAtMs:number;observedMegabytes:number|null;pid:number;startMs?:number;bootAtMs:number;label?:string;session?:string;lentSinceMs?:number;resumedAtMs?:number;handover?:GrantRecordHandoverV1;rampMilliseconds?:number;rampSlot?:boolean;retainReservation?:boolean;priority?:"batch"|"interactive";rebuildScope?:string;rebuildBookedAtMs?:number;phase?:GrantRecordPhaseV1;quiet?:boolean;arrivedAtMs?:number;upgradedAtMs?:number;grownAtMs?:number;wantedMegabytes?:number;holder?:string}>;
/** 🧬️ `GrantFormat` of the schema. */
export type GrantRecordGrantFormatV1=Readonly<{format:number}>;
/** 🧬️ `GrantStats` of the schema. */
export type GrantRecordGrantStatsV1=Readonly<{peakMegabytes:number;observations:number;deviationMegabytes:number}>;
/** 🧬️ `Handover` of the schema. */
export type GrantRecordHandoverV1=Readonly<{token:string;fromPid:number;fromStarted:string;offeredAtMs:number}>;
/** 🧬️ `Phase` of the schema. */
export type GrantRecordPhaseV1="assembly"|"plan"|"rebuild"|"execution";
/** 🧩️ The parts a writer gives and a reader returns; the format identity `format` is the codec's own. */
export type GrantRecordPartsV1=Readonly<{row:GrantRecordGrantV1;stats?:GrantRecordGrantStatsV1}>;
/** 🗂️ The paths of the files of one record. */
export type GrantRecordPathsV1=Readonly<{format:string;row:string;stats:string}>;
/** 📐️ The declared layout of the record. */
export const grantRecordV1=Object.freeze({id:"grant",folder:"grants",key:"^[A-Za-z0-9_-]{8,32}$",index:"row",formatPart:"format",formatField:"format",version:2,fingerprint:"b3e3f7ecbf6a69707a1b12ce8ca0f883588f85a3918baaa153353bcf5a08c0c5",suffixes:Object.freeze({format:".format",row:".json",stats:".stats"})} as const);
const grantRecordKeyPatternV1=new RegExp("^[A-Za-z0-9_-]{8,32}$","u");

/** 🗂️ The files of the record `key` in `directory`. */
export function grantRecordPathsV1(directory:string,key:string):GrantRecordPathsV1{
 if(!grantRecordKeyPatternV1.test(key))throw persistedRecordKeyRefusalV1("grant",key,"^[A-Za-z0-9_-]{8,32}$");
 return Object.freeze({format:join(directory,"grants",`${key}.format`),row:join(directory,"grants",`${key}.json`),stats:join(directory,"grants",`${key}.stats`)});
}

/** 🔑️ The key of the record whose index file is `file` (a name in the folder), `undefined` for any other file. */
export function grantRecordKeyV1(file:string):string|undefined{
 if(!file.endsWith(".json"))return undefined;
 const key=file.slice(0,-5);return grantRecordKeyPatternV1.test(key)?key:undefined;
}

/** ✍️ Writes the whole record `key`: every part in declared order (format, row, stats), each validated before anything is written, an absent optional part removed. */
export function writeGrantRecordV1(ports:PersistedRecordPortsV1,directory:string,key:string,parts:GrantRecordPartsV1):void{
 const paths=grantRecordPathsV1(directory,key),identity={format:2};
 if(!ports.valid("GrantFormat",identity))throw persistedRecordRefusalV1("grant",key,"format","GrantFormat");
 if(!ports.valid("Grant",parts.row))throw persistedRecordRefusalV1("grant",key,"row","Grant");
 if(parts.stats!==undefined){if(!ports.valid("GrantStats",parts.stats))throw persistedRecordRefusalV1("grant",key,"stats","GrantStats");}
 ports.write(paths.format,identity);
 ports.write(paths.row,parts.row);
 if(parts.stats===undefined)ports.remove(paths.stats);else ports.write(paths.stats,parts.stats);
}

/** ✍️ Rewrites only the part `row` of the record `key`, validated first; the other parts stay as they are. */
export function writeGrantRecordRowV1(ports:PersistedRecordPortsV1,directory:string,key:string,value:GrantRecordGrantV1):void{
 const paths=grantRecordPathsV1(directory,key);
 if(!ports.valid("Grant",value))throw persistedRecordRefusalV1("grant",key,"row","Grant");
 ports.write(paths.row,value);
}

/** ✍️ Rewrites only the part `stats` of the record `key`, validated first; the other parts stay as they are. */
export function writeGrantRecordStatsV1(ports:PersistedRecordPortsV1,directory:string,key:string,value:GrantRecordGrantStatsV1):void{
 const paths=grantRecordPathsV1(directory,key);
 if(!ports.valid("GrantStats",value))throw persistedRecordRefusalV1("grant",key,"stats","GrantStats");
 ports.write(paths.stats,value);
}

/** 📖️ Reads the record `key`: current when `format` says format 2 and every required part matches its definition (an optional part that does not is left out); any other record is foreign, with the index value and the format it declares. */
export function readGrantRecordV1(ports:PersistedRecordPortsV1,directory:string,key:string):PersistedRecordReadV1<GrantRecordPartsV1>{
 const paths=grantRecordPathsV1(directory,key),identity=ports.read(paths.format),value=ports.read(paths.row);
 const format=ports.valid("GrantFormat",identity)?(identity as {format:number}).format:undefined;
 const foreign=()=>Object.freeze({kind:"foreign" as const,key,value,format});
 if(format!==2)return foreign();
 if(!ports.valid("Grant",value))return foreign();
 const statsValue=ports.read(paths.stats);
 return Object.freeze({kind:"current" as const,key,parts:Object.freeze({row:value as GrantRecordGrantV1,...ports.valid("GrantStats",statsValue)?{stats:statsValue as GrantRecordGrantStatsV1}:{}})});
}

/** 🧹️ Removes every file of the record `key` in reverse declared order (stats, row, format), so no reader sees the index without the parts written before it. */
export function removeGrantRecordV1(ports:PersistedRecordPortsV1,directory:string,key:string):void{
 const paths=grantRecordPathsV1(directory,key);
 ports.remove(paths.stats);
 ports.remove(paths.row);
 ports.remove(paths.format);
}
