import {readFileSync} from "node:fs";
import {dirname,join} from "node:path";
import policy from "../🔣️.json" with {type:"json"};
import type {RustAggregateV1} from "../🧾️rust-source/🟦️.ts";

/** 📐️ One compile unit predicted from the aggregates it holds: its name, the aggregate files, the weighted variant count and the predicted peak. */
export type EstimateUnitV1=Readonly<{unit:string;files:readonly string[];aggregates:readonly string[];variants:number;weighted:number;megabytes:number}>;

const rules=policy.estimate;

/** 📐️ The predicted peak of one unit in whole megabytes: the base plus the declared cost per thousand weighted variants, rounded up, in integer arithmetic. The model is calibrated on the declared rows (one 695-variant unit measured at 3.7 GB; the median measured unit at 12 variants). */
export const estimateMegabytesV1=(weightedVariants:number,model:typeof rules=rules):number=>model.baseMegabytes+Math.ceil(weightedVariants*model.megabytesPerThousandVariants/1000);

/** 🔢️ The most variants a unit may hold below a megabyte ceiling under the model. */
export const estimateCapacityV1=(ceilingMegabytes:number,model:typeof rules=rules):number=>Math.max(0,Math.floor((ceilingMegabytes-model.baseMegabytes)*1000/model.megabytesPerThousandVariants));

/** 🧱️ The name of the compile unit that owns an aggregate file: the `[package] name` of the declared package manifest beside it, else the aggregate's folder. */
export function estimateUnitNameV1(root:string,file:string,model:typeof rules=rules):string{
 try{
  const manifest=readFileSync(join(root,dirname(file),...model.unitManifest),"utf8"),section=/\[package\][^[]*/u.exec(manifest)?.[0]??manifest;
  const name=/^\s*name\s*=\s*"([^"]+)"/mu.exec(section)?.[1];
  if(name!==undefined)return name;
 }catch{return dirname(file);}
 return dirname(file);
}

/** 📐️ Groups aggregates into compile units and predicts each unit's peak. A `grouped` root counts its groups at the declared weight, every other aggregate its variants. Units sorted by predicted peak, then name. */
export function estimateUnitsV1(root:string,found:readonly Readonly<{file:string;aggregate:RustAggregateV1}>[],model:typeof rules=rules):readonly EstimateUnitV1[]{
 const units=new Map<string,{files:Set<string>;aggregates:string[];variants:number;weighted:number}>();
 for(const {file,aggregate} of found){
  if(aggregate.kind!=="enum")continue;
  const unit=estimateUnitNameV1(root,file,model),row=units.get(unit)??{files:new Set<string>(),aggregates:[],variants:0,weighted:0},count=aggregate.variants.length;
  row.files.add(file);row.aggregates.push(aggregate.name);row.variants+=count;
  row.weighted+=aggregate.keys.includes("grouped")?Math.ceil(count*model.groupedVariantBasisPoints/10000):count;
  units.set(unit,row);
 }
 return [...units].map(([unit,row])=>({unit,files:[...row.files].sort(),aggregates:row.aggregates.sort(),variants:row.variants,weighted:row.weighted,megabytes:estimateMegabytesV1(row.weighted,model)})).sort((a,b)=>b.megabytes-a.megabytes||(a.unit<b.unit?-1:a.unit>b.unit?1:0));
}
