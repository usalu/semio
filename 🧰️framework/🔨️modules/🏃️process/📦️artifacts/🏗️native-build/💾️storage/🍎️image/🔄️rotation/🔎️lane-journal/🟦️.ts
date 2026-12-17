import schema from"./🧬️schema/🔣️.json"with{type:"json"};
import{validateJsonSchemaSubset}from"../../../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
export type CompilerLaneJournalObservationV1="empty"|"lane-charges"|"persistent-state"|"foreign-charge"|"incomplete-charge"|"unreadable";
type Allocation=Readonly<{id:string;owner:string;kind:string;bytes:number;phase:string}>;
/** 🔎️ Observes compiler-lane journal content without acquiring or granting retirement authority. */
export function observeCompilerLaneJournalV1(value:unknown):CompilerLaneJournalObservationV1{
 if(!Array.isArray(value))return "unreadable";
 if(value.some(row=>row!==null&&typeof row==="object"&&row.kind==="persistent-state"))return "persistent-state";
 if(value.length===0)return "empty";
 if(value.some(row=>validateJsonSchemaSubset(schema.definitions.Allocation,row,schema).length>0))return "incomplete-charge";
 const rows=value as Allocation[],owners=new Set(rows.map(row=>row.owner)),ids=new Set(rows.map(row=>row.id));
 if(owners.size!==rows.length||ids.size!==rows.length||rows.some(row=>row.kind!=="compiler-workspace"||!(row.owner==="repo:compiler:prototype"||row.owner==="repo:compiler:release")))return "foreign-charge";
 if(rows.some(row=>row.phase!=="committed"))return "incomplete-charge";
 return "lane-charges";
}
