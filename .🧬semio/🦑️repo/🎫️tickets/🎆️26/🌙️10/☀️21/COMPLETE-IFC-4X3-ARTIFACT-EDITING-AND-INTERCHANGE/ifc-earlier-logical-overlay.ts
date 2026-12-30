import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {plugin} from 'bun';
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc');
export const core=resolve(root,'🔎️details/✏️edit/private_label.ts'),ifc4=resolve(root,'🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts'),ifc2x3=resolve(root,'🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts');
export const pins=new Map([[core,'4d1a8d42edebbda8b3b217fe3ff70a07fd791a120f56913a203a04547f243a4f'],[ifc4,'db1f06dc43e4a1028608dab9b742218864033bdfe96f991f6b60bcd13b2005fe'],[ifc2x3,'367c59c8390bfe2ef4bdae2ad027bd6b12b80122e97689fdfe90be7a2223ae84']]);
const prototype=resolve(root,'🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype');
export const edition=resolve(prototype,'edition.ts'),worker=resolve(prototype,'edition-worker.ts'),source=resolve(prototype,'edition-source.ts'),panel=resolve(prototype,'earlier-property-panel.ts'),scalar=resolve(prototype,'earlier-property-scalar-ui.ts');
export const draft=resolve(prototype,'draft-replay.ts');
pins.set(draft,'33e5f971a0099a178460821dd7c46f3ffe6c1a74bd64b4e7b3f40444f0c4ed4f');
for(const [path,hash] of [[edition,'b7a15a7670fdab209ef918caa84f40b5185a6f0031bfcd37eff1bffb0f48e790'],[worker,'94405fa9d4b6c6c7128a6e4352821cee56efd256c07b93b32509a997a1c68c98'],[source,'c1a3adcbf0c520da4b44e1f8fdcab3cbbea566b873659cfc12acade2fc2f5b9b'],[panel,'67e862549a2b31774d9d9f9f9b4585734893ce7cee02b2336910b64dfbd75f71'],[scalar,'8facffb220350b3cda0be0b26f0274234f9275fbc4d273b0286fa7f497e8e37a']])pins.set(path!,hash!);
function replace(s:string,a:string,b:string,count=1){if(s.split(a).length!==count+1)throw Error('logical anchor: '+a);return s.replaceAll(a,b);}
export function coreSource(s:string){
 s=replace(s,'"IFCLABEL" | "IFCBOOLEAN" | "IFCINTEGER" | "IFCTEXT"','"IFCLABEL" | "IFCBOOLEAN" | "IFCLOGICAL" | "IFCINTEGER" | "IFCTEXT"');
 s=replace(s,'expected==="IFCBOOLEAN"?"BOOLEAN":"INTEGER"','expected==="IFCBOOLEAN"?"BOOLEAN":expected==="IFCLOGICAL"?"LOGICAL":"INTEGER"');
 s=replace(s,'else if(expected==="IFCBOOLEAN"){const e=graph.values.enumeration(typed.items[0]);if(e!=="T"&&e!=="F")throw Error("ifc.scalar.type");value=e;}','else if(expected==="IFCBOOLEAN"||expected==="IFCLOGICAL"){const e=graph.values.enumeration(typed.items[0]);if(e!=="T"&&e!=="F"&&(expected!=="IFCLOGICAL"||e!=="U"))throw Error("ifc.scalar.type");value=e;}');
 s=replace(s,'expected:"IFCBOOLEAN"|"IFCINTEGER"|"IFCTEXT"','expected:"IFCBOOLEAN"|"IFCLOGICAL"|"IFCINTEGER"|"IFCTEXT"');
 s=replace(s,'value:expected==="IFCBOOLEAN"?{kind:"boolean" as const,value:proof.value==="T"}:','value:expected==="IFCBOOLEAN"?{kind:"boolean" as const,value:proof.value==="T"}:expected==="IFCLOGICAL"?{kind:"logical" as const,value:proof.value as "T"|"F"|"U"}:');
 s=replace(s,'export type PrivateScalarValue={kind:"boolean";value:boolean}','export type PrivateScalarValue={kind:"logical";value:"T"|"F"|"U"}|{kind:"boolean";value:boolean}');
 s=replace(s,'if(kind==="boolean"&&typeof value==="boolean")return{kind,value};','if(kind==="boolean"&&typeof value==="boolean")return{kind,value};if(kind==="logical"&&(value==="T"||value==="F"||value==="U"))return{kind,value};');return s;
}
export function ownerSource(s:string,edition:'IFC4'|'IFC2X3'){
 s=replace(s,'expected:"IFCBOOLEAN"|"IFCINTEGER"|"IFCTEXT"','expected:"IFCBOOLEAN"|"IFCLOGICAL"|"IFCINTEGER"|"IFCTEXT"');
 s=replace(s,'expected.kind==="boolean"?"IFCBOOLEAN":expected.kind==="text"?"IFCTEXT":"IFCINTEGER"','expected.kind==="boolean"?"IFCBOOLEAN":expected.kind==="logical"?"IFCLOGICAL":expected.kind==="text"?"IFCTEXT":"IFCINTEGER"');
 s=replace(s,'expected.kind==="boolean"?item?.kind!=="enum"||item.value!==(expected.value?"T":"F"):expected.kind==="text"','expected.kind==="boolean"?item?.kind!=="enum"||item.value!==(expected.value?"T":"F"):expected.kind==="logical"?item?.kind!=="enum"||item.value!==expected.value:expected.kind==="text"');
 const next=edition==='IFC4'?'{kind:"typedValue",value:{name:"IFCLOGICAL",items:[{kind:"enum",value:next.value}]}}':'{kind:"typed",typeName:"IFCLOGICAL",values:[{kind:"enum",value:next.value}]}';
 s=replace(s,':next.kind==="text"?',`:next.kind==="logical"?${next}:next.kind==="text"?`);
 s=replace(s,'value.kind==="boolean"?"IFCBOOLEAN":value.kind==="text"?"IFCTEXT":"IFCINTEGER"','value.kind==="boolean"?"IFCBOOLEAN":value.kind==="logical"?"IFCLOGICAL":value.kind==="text"?"IFCTEXT":"IFCINTEGER"');return s;
}
export function editionSource(s:string){s=replace(s,'"IFCBOOLEAN"|"IFCINTEGER"|"IFCTEXT"','"IFCBOOLEAN"|"IFCLOGICAL"|"IFCINTEGER"|"IFCTEXT"',2);s=replace(s,'expected!=="IFCBOOLEAN"&&expected!=="IFCINTEGER"','expected!=="IFCBOOLEAN"&&expected!=="IFCLOGICAL"&&expected!=="IFCINTEGER"');return replace(s,'expected==="IFCBOOLEAN"?"boolean":expected==="IFCTEXT"','expected==="IFCBOOLEAN"?"boolean":expected==="IFCLOGICAL"?"logical":expected==="IFCTEXT"');}
export function workerSource(s:string){s=replace(s,'"IFCBOOLEAN"|"IFCINTEGER"|"IFCTEXT"','"IFCBOOLEAN"|"IFCLOGICAL"|"IFCINTEGER"|"IFCTEXT"');return replace(s,'expected!=="IFCBOOLEAN"&&expected!=="IFCINTEGER"','expected!=="IFCBOOLEAN"&&expected!=="IFCLOGICAL"&&expected!=="IFCINTEGER"');}
export function exportSource(s:string){return replace(s,':change.value.kind==="text"?',':change.value.kind==="logical"?{kind:"typedValue",value:{name:"IFCLOGICAL",items:[{kind:"enum",value:change.value.value}]}}:change.value.kind==="text"?');}
export function scalarSource(s:string){s=replace(s,'export type EarlierScalarValue={kind:"boolean";value:boolean}','export type EarlierScalarValue={kind:"logical";value:"T"|"F"|"U"}|{kind:"boolean";value:boolean}');return replace(s,' if(type==="IFCBOOLEAN")',' if(type==="IFCLOGICAL")return input==="T"||input==="F"||input==="U"?{kind:"logical",value:input}:null;\n if(type==="IFCBOOLEAN")');}
export function panelSource(s:string){s=replace(s,'"IFCBOOLEAN"|"IFCINTEGER"|"IFCTEXT"','"IFCBOOLEAN"|"IFCLOGICAL"|"IFCINTEGER"|"IFCTEXT"',2);s=replace(s,'row.value.type==="IFCBOOLEAN"||row.value.type==="IFCINTEGER"','row.value.type==="IFCBOOLEAN"||row.value.type==="IFCLOGICAL"||row.value.type==="IFCINTEGER"');s=replace(s,'booleanField.hidden=kind!=="IFCBOOLEAN";','booleanField.hidden=kind!=="IFCBOOLEAN"&&kind!=="IFCLOGICAL";const unknown=get<HTMLOptionElement>("property-unknown");unknown.hidden=kind!=="IFCLOGICAL";unknown.disabled=kind!=="IFCLOGICAL";');return s;}
export function draftSource(s:string){return replace(s,':record.kind==="integer"&&typeof record.value===',':record.kind==="logical"&&typeof record.value==="string"?parseScalarDraft("IFCLOGICAL",record.value):record.kind==="integer"&&typeof record.value===');}
export function updates(){const transforms=new Map([[core,coreSource],[ifc4,(s:string)=>ownerSource(s,'IFC4')],[ifc2x3,(s:string)=>ownerSource(s,'IFC2X3')],[edition,editionSource],[worker,workerSource],[source,exportSource],[panel,panelSource],[scalar,scalarSource],[draft,draftSource]]);return new Map([...pins].map(([path,hash])=>{const s=readFileSync(path,'utf8');if(createHash('sha256').update(s).digest('hex')!==hash)throw Error('logical preimage changed '+path);return [path,transforms.get(path)!(s)] as const;}));}
export function overlayPlugin(){const sources=updates();return {name:'earlier-logical',setup(build:any){for(const [path,contents] of sources){const filter=new RegExp('^'+path.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');build.onLoad({filter},()=>({contents,loader:'ts',resolveDir:dirname(path)}));}}};}
export function register(){plugin(overlayPlugin());}
