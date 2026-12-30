import schema from "../🧬️schema/🔣️.json" with {type:"json"};

/** 🪙️ How a store admits a write that does not fit, when the usage figure is measured again, how close to its cap a store may sit before it is reported and when the unit cache retirement runs on its own (single source: the sibling schema document, definition `Admission`). */
export type CasAdmissionV1=Readonly<{version:1;hardFloorShare:number;controlBytes:number;transientReserveBytes:number;censusMaximumMilliseconds:number;usageMaximumMilliseconds:number;evictWaitMilliseconds:number;pinnedRefreshMilliseconds:number;marginBasisPoints:number;retirement:Readonly<{intervalMilliseconds:number;cooldownMilliseconds:number;tickMilliseconds:number;highWatermarkBasisPoints:number}>}>;
/** 🪙️ The declared admission policy of the schema. */
export const CAS_ADMISSION_V1:CasAdmissionV1=Object.freeze(JSON.parse(JSON.stringify(schema.definitions.Admission.const)) as CasAdmissionV1);

/** 🪙️ What a store knows when a write arrives: the partition (free bytes, the hard reserve), what the store holds against the cap in force, the bytes the write adds and the bytes a collection may take at once (unreferenced and expired objects of a census that is still believed, else 0). */
export type CasAdmitInputV1=Readonly<{freeBytes:number;reserveBytes:number;usedBytes:number;capBytes:number;incomingBytes:number;evictableBytes:number}>;
/** 🪙️ The verdict: the write fits, it is admitted while the collection makes room (`needBytes` to collect), or it is refused because the partition would fall below the hard floor or nothing collectable covers the shortfall. */
export type CasAdmitVerdictV1=Readonly<{action:"admit"|"admit-evict"|"refuse";reason:"fits"|"evicting"|"hard-floor"|"nothing-evictable";needBytes:number}>;

/** 🎟️ The reserve a write has to leave free: the whole reserve, and for a transient write (a source or input of a running operation, gone with its lease) `transientReserveBytes` less, never below `hardFloorShare` of it.
 * @see ../🚦️guard/🧪️tests/🎟️transient-reserve/🐍️.py */
export const casWriteReserveBytesV1=(reserveBytes:number,transient:boolean,policy:Pick<CasAdmissionV1,"hardFloorShare"|"transientReserveBytes">=CAS_ADMISSION_V1):number=>transient?Math.max(Math.floor(reserveBytes*policy.hardFloorShare),reserveBytes-policy.transientReserveBytes):reserveBytes;

/** 🎛️ Whether a write is control data (the request, action, command and directory blobs of a remote execution, at most `controlBytes`) that the store takes whatever its cap and its collectable bytes say, as long as the partition stays above `hardFloorShare` of its reserve: it never waits for a collection, so a store held over its cap by pinned content cannot stall every remote execution for the whole admission budget. */
export function casControlWriteV1(input:Readonly<{freeBytes:number;reserveBytes:number;incomingBytes:number}>,policy:Pick<CasAdmissionV1,"hardFloorShare"|"controlBytes">=CAS_ADMISSION_V1):boolean{
 return input.incomingBytes<=policy.controlBytes&&input.freeBytes-input.incomingBytes>=Math.floor(input.reserveBytes*policy.hardFloorShare);
}

/** 🪙️ Evicts before it refuses: the shortfall is the larger of what the write takes from the reserve and what it adds over the cap; no shortfall admits, a shortfall the collectable bytes cover admits and starts the collection, and only a write that would leave the partition below `hardFloorShare` of its reserve, or whose shortfall nothing collectable covers, is refused. Pure and deterministic; the independent Python oracle in the tests judges the same cases. */
export function casAdmitVerdictV1(input:CasAdmitInputV1,policy:Pick<CasAdmissionV1,"hardFloorShare">=CAS_ADMISSION_V1):CasAdmitVerdictV1{
 const verdict=(action:CasAdmitVerdictV1["action"],reason:CasAdmitVerdictV1["reason"],needBytes:number):CasAdmitVerdictV1=>Object.freeze({action,reason,needBytes}),need=Math.max(0,input.reserveBytes+input.incomingBytes-input.freeBytes,input.usedBytes+input.incomingBytes-input.capBytes);
 if(need===0)return verdict("admit","fits",0);
 if(input.freeBytes-input.incomingBytes<Math.floor(input.reserveBytes*policy.hardFloorShare))return verdict("refuse","hard-floor",need);
 return input.evictableBytes>=need?verdict("admit-evict","evicting",need):verdict("refuse","nothing-evictable",need);
}

/** 🧺️ The bytes a collection may take at once from a census: its unreferenced and expired objects, believed only while the census is younger than `censusMaximumMilliseconds` and newer than the last sweep that already took them; anything else is 0. */
export function casEvictableBytesV1(census:Readonly<{atMs:number;classes:Readonly<Record<"unreferenced"|"expired",Readonly<{bytes:number}>>>}>|undefined,nowMs:number,sweptAtMs:number|undefined,policy:Pick<CasAdmissionV1,"censusMaximumMilliseconds">=CAS_ADMISSION_V1):number{
 if(census===undefined||nowMs<census.atMs||nowMs-census.atMs>policy.censusMaximumMilliseconds||sweptAtMs!==undefined&&sweptAtMs>=census.atMs)return 0;
 return census.classes.unreferenced.bytes+census.classes.expired.bytes;
}

/** 🕰️ Whether a usage figure measured at `atMs` is too old to judge a write by and the store has to be measured again. */
export const casUsageStaleV1=(atMs:number|undefined,nowMs:number,policy:Pick<CasAdmissionV1,"usageMaximumMilliseconds">=CAS_ADMISSION_V1):boolean=>atMs===undefined||nowMs<atMs||nowMs-atMs>policy.usageMaximumMilliseconds;

/** 🚏️ How close a store sits to its limits: `over` above its cap in force or with the partition below its reserve, `near` within `marginBasisPoints` of the cap or with the free bytes of the partition within that share of the cap above the reserve, else `ok`; the share is of the cap, so a large store tolerates a larger absolute margin. */
export function casStoreMarginV1(input:Readonly<{usedBytes:number;capBytes:number;freeBytes:number;reserveBytes:number}>,policy:Pick<CasAdmissionV1,"marginBasisPoints">=CAS_ADMISSION_V1):"ok"|"near"|"over"{
 const margin=Math.floor(input.capBytes*policy.marginBasisPoints/10000);
 if(input.usedBytes>input.capBytes||input.freeBytes<input.reserveBytes)return "over";
 return input.usedBytes>=input.capBytes-margin||input.freeBytes<input.reserveBytes+margin?"near":"ok";
}

/** 🗓️ Why the unit cache retirement runs now: its schedule came due, the store holds `highWatermarkBasisPoints` of its cap in force, or the partition is within the margin of its reserve. */
export type UnitRetirementReasonV1="interval"|"high-watermark"|"reserve";
/** 🗓️ What the schedule remembers of its last pressure pass that retired nothing: how many passes in a row did so, the store it saw and when it ended; it makes the next pressure pass wait `cooldownMilliseconds` doubled per futile pass, never longer than the interval. */
export type UnitRetirementFutileV1=Readonly<{passes:number;usedBytes:number|undefined;capBytes:number;atMs:number}>;
/** 🗓️ The facts the schedule decides on. */
export type UnitRetirementDueInputV1=Readonly<{nowMs:number;lastRunMs:number|undefined;running:boolean;usedBytes:number|undefined;capBytes:number;freeBytes:number|undefined;reserveBytes:number;futile?:UnitRetirementFutileV1}>;

/** 🗓️ Which pressure the measured store is under: it holds `highWatermarkBasisPoints` of its cap in force (`high-watermark`) or the partition is within the margin of its reserve (`reserve`); unknown sizes are no pressure. */
export function unitRetirementPressureV1(input:Pick<UnitRetirementDueInputV1,"usedBytes"|"capBytes"|"freeBytes"|"reserveBytes">,policy:Pick<CasAdmissionV1,"marginBasisPoints"|"retirement">=CAS_ADMISSION_V1):"high-watermark"|"reserve"|undefined{
 if(input.usedBytes!==undefined&&input.usedBytes*10000>=input.capBytes*policy.retirement.highWatermarkBasisPoints)return "high-watermark";
 if(input.freeBytes!==undefined&&input.freeBytes<input.reserveBytes+Math.floor(input.capBytes*policy.marginBasisPoints/10000))return "reserve";
 return undefined;
}

/** 🗓️ How long a pressure pass waits after `passes` futile ones in a row: the cooldown doubled per pass, never longer than the interval (a pass that retires nothing at the cap is not repeated every minute). */
export const unitRetirementBackoffV1=(passes:number,policy:Pick<CasAdmissionV1,"retirement">=CAS_ADMISSION_V1):number=>Math.min(policy.retirement.intervalMilliseconds,policy.retirement.cooldownMilliseconds*2**Math.min(Math.max(passes,0),30));

/** 🗓️ Decides whether the retirement runs now: never while one runs or within the cooldown of the last run; then, when the store is at its high watermark or the partition near its reserve, at once unless the passes before it retired nothing (then after `unitRetirementBackoffV1`), else when the interval is over (an unknown last run is due). The pressure rules read the measured store, never a guess: an unknown size or free space triggers nothing but the schedule. */
export function unitRetirementDueV1(input:UnitRetirementDueInputV1,policy:Pick<CasAdmissionV1,"marginBasisPoints"|"retirement">=CAS_ADMISSION_V1):Readonly<{run:boolean;reason?:UnitRetirementReasonV1}>{
 const none=Object.freeze({run:false}),due=(reason:UnitRetirementReasonV1)=>Object.freeze({run:true,reason}),since=input.lastRunMs===undefined?Infinity:input.nowMs-input.lastRunMs;
 if(input.running||since<policy.retirement.cooldownMilliseconds)return none;
 const pressure=unitRetirementPressureV1(input,policy);
 if(pressure!==undefined)return input.futile!==undefined&&input.nowMs-input.futile.atMs<unitRetirementBackoffV1(input.futile.passes,policy)?none:due(pressure);
 return since>=policy.retirement.intervalMilliseconds?due("interval"):none;
}
