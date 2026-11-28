import schema from"./m23.json"with{type:"json"};

const P=schema.definitions.Policy.const,texts=schema.definitions.Texts.const;
/** 🛡️ The one retention rule of the machine's caches: the minimum age and the bounds of the eviction row log.
 * @see ./🧬️schema/🔣️.json */
export const HOST_BUDGET_RETENTION_POLICY_V1=P;
/** 🛡️ Whether an entry created at `createdMs` is still younger than the minimum age at `nowMs`: the guard every cache applies before it removes anything for capacity. */
export const hostBudgetRetentionYoungV1=(nowMs:number,createdMs:number,minimumAgeMs:number=P.minimumAgeMilliseconds):boolean=>nowMs-createdMs<minimumAgeMs;
/** 🛡️ The order of the removable: least recently read first, ties by id. */
export const hostBudgetRetentionCompareV1=(left:Readonly<{id:string;lastReadMs:number}>,right:Readonly<{id:string;lastReadMs:number}>):number=>left.lastReadMs-right.lastReadMs||(left.id<right.id?-1:left.id>right.id?1:0);
export type HostBudgetRetentionCandidateV1=Readonly<{id:string;bytes:number;createdMs:number;lastReadMs:number}>;
export type HostBudgetRetentionOrderV1=Readonly<{eligible:readonly string[];guarded:readonly string[]}>;

/** 🛡️ Orders what may be removed under pressure by the rule the remote cache and the local unit store share: an entry younger than the minimum age (since it was created) is guarded and never offered, every other goes least recently read first, ties by id. Pure and language-agnostic: the Python model beside the tests orders the same candidates alike.
 * @see ./🧬️schema/🔣️.json */
export function hostBudgetRetentionOrderV1(candidates:readonly HostBudgetRetentionCandidateV1[],nowMs:number,minimumAgeMs:number=P.minimumAgeMilliseconds):HostBudgetRetentionOrderV1{
 const young=(row:HostBudgetRetentionCandidateV1):boolean=>hostBudgetRetentionYoungV1(nowMs,row.createdMs,minimumAgeMs);
 return{eligible:candidates.filter(row=>!young(row)).sort(hostBudgetRetentionCompareV1).map(row=>row.id),guarded:candidates.filter(young).map(row=>row.id).sort()};
}

export type EvictionRowV1=Readonly<{version:1;atMs:number;pid:number;kind:"entry"|"unit"|"lane"|"session"|"object";reason:string;role:string;lane?:string;crate?:string;key?:string;path?:string;ageMs:number|null;lastUseMs:number|null;bytes:number|null}>;
export type EvictionSummaryV1=Readonly<{rows:number;bytes:number;young:number;byReason:Readonly<Record<string,number>>;firstMs:number|null;lastMs:number|null}>;
/** 📒️ Sums the eviction rows: how many, how many bytes, how many were younger than the minimum age when removed (the rule above broken), by reason, first and last time. Pure. */
export function hostBudgetEvictionSummaryV1(rows:readonly EvictionRowV1[],minimumAgeMs:number=P.minimumAgeMilliseconds):EvictionSummaryV1{
 const byReason:Record<string,number>={};let bytes=0,young=0,firstMs:number|null=null,lastMs:number|null=null;
 for(const row of rows){byReason[row.reason]=(byReason[row.reason]??0)+1;bytes+=row.bytes??0;if(row.ageMs!==null&&row.ageMs<minimumAgeMs)young++;firstMs=firstMs===null?row.atMs:Math.min(firstMs,row.atMs);lastMs=lastMs===null?row.atMs:Math.max(lastMs,row.atMs);}
 return{rows:rows.length,bytes,young,byReason,firstMs,lastMs};
}
/** 💬️ The bilingual status lines of the eviction rows (English then German). */
export function hostBudgetEvictionLinesV1(summary:EvictionSummaryV1,minimumAgeMs:number=P.minimumAgeMilliseconds):readonly string[]{
 const fill=(text:string,values:Readonly<Record<string,string|number>>):string=>text.replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]??""));
 const reasons=Object.entries(summary.byReason).sort((a,b)=>b[1]-a[1]||(a[0]<b[0]?-1:1)).map(([name,count])=>name+" "+count).join(", ")||"-";
 return(["en","de"] as const).map(language=>summary.rows===0?texts.none[language]:fill(texts.status[language],{rows:summary.rows,young:summary.young,hours:Math.round(minimumAgeMs/3600000),bytes:summary.bytes,reasons}));
}
