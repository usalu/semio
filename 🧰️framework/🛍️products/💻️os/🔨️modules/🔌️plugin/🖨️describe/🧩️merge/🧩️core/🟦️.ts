import {isDeepStrictEqual} from "node:util";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {encodePackValue,packValueToExactJson,type PackValue} from "../../../../../../../🔨️modules/🎁️packs/🟦️.ts";
import {decodeDescriptorPairBytesV1,verifySemanticDescriptorPairBytesV1} from "../../../📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

export type DescriptorMergeRosterV1=Readonly<{version:1;pluginId:string;packageId:string;mode:"prototype"|"release";shards:readonly Readonly<{package:string;manifest:string;component:string;apps:readonly string[]}>[]}>;

function mergeDescriptorRowsV1(roster:DescriptorMergeRosterV1,rows:any[]):any{
 if(rows.length!==roster.shards.length||!rows.length)throw Error("Exact descriptor shard count required");
 for(const field of ["package","manifest","component"] as const)if(new Set(roster.shards.map(row=>row[field])).size!==rows.length)throw Error("Distinct descriptor shard roster required");
 const apps=roster.shards.flatMap(row=>row.apps);if(new Set(apps).size!==apps.length)throw Error("Disjoint descriptor app roster required");
 const common=(row:any)=>{const {components,...rest}=row,{apps,capabilities,...manifest}=rest.manifest,{fileTypes,panels,...contributions}=rest.contributions;return {...rest,manifest,contributions};};
 const reference=common(rows[0]),mergedApps:any[]=[],components:any[]=[],fileTypes:any[]=[],panels:any[]=[],firstCapabilities=rows[0].manifest.capabilities===undefined?[]:rows[0].manifest.capabilities;
 if(!Array.isArray(firstCapabilities))throw Error("Invalid manifest capabilities");
 const capabilities:any[]=[...firstCapabilities],nonApp=capabilities.filter(value=>value.scope!=="app");let hasFiles=false,hasPanels=false;
 for(let i=0;i<rows.length;i++){
  const row=rows[i],expected=roster.shards[i];if(row.packageId!==roster.packageId||row.manifest?.pluginId!==roster.pluginId||!isDeepStrictEqual(reference,common(row)))throw Error("Matching shard identity and shared descriptor required");
  const memberCapabilities=row.manifest.capabilities===undefined?[]:row.manifest.capabilities;if(!Array.isArray(memberCapabilities)||!isDeepStrictEqual(nonApp,memberCapabilities.filter((value:any)=>value.scope!=="app")))throw Error("Matching non-app capabilities required");
  for(const value of memberCapabilities)if(value.scope==="app"&&!capabilities.some(old=>isDeepStrictEqual(old,value)))capabilities.push(value);
  const names=row.manifest.apps.map((app:any)=>app.id);if(!isDeepStrictEqual(names,expected.apps)||!isDeepStrictEqual(row.components,[{id:expected.component,apps:expected.apps}]))throw Error("Exact shard app and component coverage required");
  mergedApps.push(...row.manifest.apps);components.push(...row.components);
  if(row.contributions.fileTypes!==undefined){if(!Array.isArray(row.contributions.fileTypes))throw Error("Invalid file types");hasFiles=true;for(const value of row.contributions.fileTypes)if(!fileTypes.some(old=>isDeepStrictEqual(old,value)))fileTypes.push(value);}
  if(row.contributions.panels!==undefined){if(!Array.isArray(row.contributions.panels))throw Error("Invalid panels");hasPanels=true;panels.push(...row.contributions.panels);}
 }
 return {...reference,manifest:{...reference.manifest,apps:mergedApps,capabilities},components,contributions:{...reference.contributions,...hasFiles?{fileTypes}:{},...hasPanels?{panels}:{}}};
}

/** 🧬️ Combines exact semantic pair data; the caller must retain and authenticate their component artifacts. */
export function combineComponentDescriptorPairsV1(value:unknown,pairs:readonly Readonly<{jsonBytes:Uint8Array;packBytes:Uint8Array}>[]):Readonly<{jsonBytes:Uint8Array;packBytes:Uint8Array}>{
 if(validateJsonSchemaSubset(schema,value).length)throw Error("Closed exact descriptor roster required");const roster=value as DescriptorMergeRosterV1;
 const rows=pairs.map(pair=>{verifySemanticDescriptorPairBytesV1(pair.jsonBytes,pair.packBytes);return decodeDescriptorPairBytesV1(pair.jsonBytes,pair.packBytes).packed;});
 const merged=mergeDescriptorRowsV1(roster,rows),packBytes=encodePackValue(merged),jsonBytes=new TextEncoder().encode(JSON.stringify(packValueToExactJson(merged as PackValue))+"\n");verifySemanticDescriptorPairBytesV1(jsonBytes,packBytes);return Object.freeze({jsonBytes,packBytes});
}

