import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {plugin} from 'bun';
export const sourceFile=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/source-edits.ts');
export const preimage='8860e55e66b241e6863fc0aaef0a2d3bd6017453b9441dcee4c2307612693ba1';
function replace(input:string,a:string,b:string){if(input.split(a).length!==2)throw Error('Scalar source anchor: '+a.slice(0,100));return input.replace(a,b);}
export function scalarSource(input:string){
 input=replace(input,'import { captureIfcIoControlScope, ifcCheckpoint, type IfcIoControl }','import { captureIfcIoControlScope, ifcCheckpoint, runIfcIoSteps, type IfcIoControl }');
 input=replace(input,'import { IfcStepReader }',`import { ifc4x3Catalog } from '../🧬️schema/📚️catalog/🟦️.ts';
import { checkIfcValueDomainSteps } from '../../../../../📚️catalog/⚖️domain/🟦️.ts';
import { ifcNumber } from '../🚪️io/step.ts';
import { IfcStepReader }`);
 input=replace(input,'typedPropertySlots?: ReadonlyMap<bigint, ReadonlySet<number>>;', 'typedPropertySlots?: ReadonlyMap<bigint, ReadonlySet<number>>; typedPropertyBefore?: SourceSlots;');
 input=replace(input,'"typed-label" | "typed-boolean" | "typed-integer" | "typed-text" | undefined','"typed-label" | "typed-boolean" | "typed-integer" | "typed-text" | "typed-logical" | "typed-real" | "typed-identifier" | undefined');
 input=replace(input,'  if (value.kind === "string" || value.kind === "unset")',`  if(allowLabel && value.kind==='typedValue' && value.value.items.length===1){const item=value.value.items[0],name=value.value.name;if(name==='IFCLOGICAL'&&item?.kind==='enum'&&['T','F','U'].includes(item.value))return 'typed-logical';if(name==='IFCIDENTIFIER'&&item?.kind==='string')return 'typed-identifier';if(['IFCREAL','IFCLENGTHMEASURE','IFCPOSITIVELENGTHMEASURE','IFCAREAMEASURE','IFCVOLUMEMEASURE','IFCMASSMEASURE','IFCTIMEMEASURE'].includes(name)&&item?.kind==='real')return 'typed-real';}
  if (value.kind === "string" || value.kind === "unset")`);
 input=replace(input,'export async function planIfc4x3Source(diffs: readonly IfcDiff[], control: IfcIoControl = {}): Promise<SourcePlan | undefined> {','async function planIfc4x3SourceInternal(diffs: readonly IfcDiff[], control: IfcIoControl = {}, allowTyped = false): Promise<SourcePlan | undefined> {');
 input=replace(input,'if (!await sourceValueKind(value, control)) return;','if (!await sourceValueKind(value, control, allowTyped)) return;');
 input=replace(input,'  return { entities: planned, removed, addedIds, fileName };\n}',`  const typedPropertySlots=new Map<bigint,ReadonlySet<number>>();
  if(allowTyped)for(const [id,slots] of planned){const typed=new Set<number>();for(const [index,value] of slots)if(value.kind==='typedValue')typed.add(index);if(typed.size)typedPropertySlots.set(id,typed);}
  return { entities: planned, removed, addedIds, fileName, typedPropertySlots };
}
/** 🪶 Plan the existing untyped source lane. */
export async function planIfc4x3Source(diffs:readonly IfcDiff[],control:IfcIoControl={}):Promise<SourcePlan|undefined>{return planIfc4x3SourceInternal(diffs,control);}`);
 input=replace(input,'output: SourceEdit[], labels?: ReadonlySet<number>): Promise<boolean>', 'output: SourceEdit[], labels?: ReadonlySet<number>, expected?: ReadonlyMap<number,IfcValue>): Promise<boolean>');
 input=replace(input,'        if (!kind || kind !== await sourceValueKind(replacement, reader.control, allowLabel)) return false;',`        if (!kind || kind !== await sourceValueKind(replacement, reader.control, allowLabel)) return false;
        const original=expected?.get(slot);
        if(original){
          if(!equalIfcValue(before,original)||before.kind!=='typedValue'||replacement.kind!=='typedValue'||before.value.name!==replacement.value.name||before.value.items.length!==1||replacement.value.items.length!==1)return false;
          try{for(const value of [before.value.items[0]!,replacement.value.items[0]!]){await runIfcIoSteps(checkIfcValueDomainSteps(ifc4x3Catalog,{kind:'named',name:before.value.name},value),reader.control,'source-property-domain');if(before.value.name==='IFCPOSITIVELENGTHMEASURE'&&ifcNumber(value)<=0)return false;}}catch(error){reader.control.signal?.throwIfAborted();if(error instanceof Error&&error.message.startsWith('ifc-domain-'))return false;throw error;}
        }`);
 input=replace(input,'        await reader.word();\n        if (!await inspectArguments(reader, slots, output, requested.typedPropertySlots?.get(id))) return;',`        const name=await reader.word(),expected=requested.typedPropertyBefore?.get(id);
        if(expected&&(name!=='IFCPROPERTYSINGLEVALUE'||expected.size!==1||!expected.has(2)))return;
        if (!await inspectArguments(reader, slots, output, requested.typedPropertySlots?.get(id),expected)) return;`);
 input=replace(input,'  const active: IfcDiff[] = [];','  const active: typeof events[number][] = [];');
 input=replace(input,'    else active.push(event.diff);','    else active.push(event);');
 input=replace(input,'  const plan = await planIfc4x3Source(active, control);',`  const diffs:IfcDiff[]=[];for(const [index,event] of active.entries()){if(index%1024===0)await ifcCheckpoint(control,'source-property-history',index,active.length);diffs.push(event.diff);}
  const plan = await planIfc4x3SourceInternal(diffs, control, true);`);
 input=replace(input,'  if (!plan.addedIds?.size) return plan;\n  const snapshot = await history.readSnapshot({ signal: control.signal, onProgress: control.progress, yieldEvery: 256 });',`  if (!plan.addedIds?.size&&!plan.typedPropertySlots?.size) return plan;
  const snapshot = await history.readSnapshot({ signal: control.signal, onProgress: control.progress, yieldEvery: 256 });
  if(plan.typedPropertySlots?.size){
    const remaining=new Set(plan.typedPropertySlots.keys()),before=new Map<bigint,Map<number,IfcValue>>();let scanned=0;
    for(const entity of snapshot.entities){if(++scanned%1024===0)await ifcCheckpoint(control,'source-property-owners',scanned,snapshot.entities.length);const slots=plan.typedPropertySlots.get(entity.id);if(!slots)continue;if(entity.name!=='IFCPROPERTYSINGLEVALUE'||entity.complex?.length||entity.args.length!==4||slots.size!==1||!slots.has(2)||!equalIfcValue(entity.args[2]!,plan.entities.get(entity.id)!.get(2)!))return;remaining.delete(entity.id);}
    if(remaining.size)return;
    let visited=0;for(const event of active){const inverses=new Map<bigint,Map<number,IfcValue>>();for(const change of event.inverse.entities?.modified??[]){if(++visited%1024===0)await ifcCheckpoint(control,'source-property-before',visited,0);if(!plan.typedPropertySlots.has(change.id))continue;const values=new Map<number,IfcValue>();for(const entry of change.diff.args?.modified??[]){if(++visited%1024===0)await ifcCheckpoint(control,'source-property-before',visited,0);values.set(entry.index,entry.value);}inverses.set(change.id,values);}for(const change of event.diff.entities?.modified??[]){if(++visited%1024===0)await ifcCheckpoint(control,'source-property-before',visited,0);const slots=plan.typedPropertySlots.get(change.id);if(!slots)continue;for(const entry of change.diff.args?.modified??[]){if(++visited%1024===0)await ifcCheckpoint(control,'source-property-before',visited,0);if(!slots.has(entry.index)||before.get(change.id)?.has(entry.index))continue;const inverse=inverses.get(change.id)?.get(entry.index);if(!inverse)return;let values=before.get(change.id);if(!values){values=new Map();before.set(change.id,values);}values.set(entry.index,inverse);}}}
    if(before.size!==plan.typedPropertySlots.size)return;
    plan.typedPropertyBefore=before;
  }
  if(!plan.addedIds?.size)return history.revision===revision?plan:undefined;`);
 return input;
}
export function register(){const source=readFileSync(sourceFile,'utf8');if(createHash('sha256').update(source).digest('hex')!==preimage)throw Error('Scalar source preimage changed');const contents=scalarSource(source);plugin({name:'scalar-source',setup(build){const filter=new RegExp('^'+sourceFile.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');build.onLoad({filter},()=>({contents,loader:'ts',resolveDir:dirname(sourceFile)}));}});}
