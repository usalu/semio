/** 📦 Carries proved conversion length metadata to the read-only property panel. */
import assert from 'node:assert/strict';import {readFileSync} from 'node:fs';import {resolve} from 'node:path';
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc');
export const ownerPath=resolve(root,'🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts'),queryPath=resolve(root,'🔎️details/✏️edit/earlier_property_query.ts'),panelPath=resolve(root,'🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/earlier-property-panel.ts');
const variant='{kind:"conversion-length";id:bigint;via:"project";dimension:"length";unit:Extract<DepthLengthUnit,{kind:"conversion"}>';
function once(source:string,before:string,after:string){assert.equal(source.split(before).length,2,before);return source.replace(before,()=>after)}
/** 🧷 Uses only the already fenced wall project-length conversion. */
export function wallPropertyUnitUpdates(base:ReadonlyMap<string,string>):Map<string,string>{const updates=new Map(base),read=(p:string)=>updates.get(p)??readFileSync(p,'utf8');let owner=read(ownerPath),query=read(queryPath),panel=read(panelPath);
 owner=once(owner,'if(scale10===undefined){row.editable=false;continue}','if(scale10===undefined){if(dimension!=="length"||railPlan.lengthUnit.kind!=="conversion")throw Error("ifc.depth.unit");row.value={...row.value,unit:{kind:"conversion-length",id,via:"project",dimension:"length",unit:railPlan.lengthUnit}};row.editable=false;continue}');
 const tail='dimension:"length"|"area"|"volume"|"angle"|"temperature"|"temperature-celsius"|"mass";scale10:number}';
 query='import type {DepthLengthUnit} from "./depth-length-unit.ts";\n'+once(query,tail,tail+' | '+variant+'}');
 panel='import {readDepthLengthUnit,depthLengthSymbol,type DepthLengthUnit} from "../../../../../🔎️details/✏️edit/depth-length-unit.ts";\n'+once(panel,tail,tail+' | '+variant+'}');
 panel=once(panel,'(row.value.unit.kind !== "project" && !(row.value.unit.kind === "explicit"', '(row.value.unit.kind !== "project" && !(row.value.unit.kind === "conversion-length" && row.value.kind === "quantity" && row.value.type === "IFCQUANTITYLENGTH" && row.value.unit.via === "project" && row.value.unit.dimension === "length" && idValid(row.value.unit.id) && readDepthLengthUnit(row.value.unit.unit)?.kind === "conversion") && !(row.value.unit.kind === "explicit"');
 panel=once(panel,'row.value.unit.kind==="explicit"?text.explicitUnit+" #"+row.value.unit.id:(row.value.unit.via', 'row.value.unit.kind==="explicit"?text.explicitUnit+" #"+row.value.unit.id:row.value.unit.kind==="conversion-length"?text.resolvedProject+": "+depthLengthSymbol(row.value.unit.unit):(row.value.unit.via');
 updates.set(ownerPath,owner);updates.set(queryPath,query);updates.set(panelPath,panel);return updates;}
