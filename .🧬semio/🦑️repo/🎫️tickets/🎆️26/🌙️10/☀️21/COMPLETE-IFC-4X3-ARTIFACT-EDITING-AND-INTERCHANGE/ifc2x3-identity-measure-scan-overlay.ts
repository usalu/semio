import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {plugin} from 'bun';
export const file=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-worker.ts');
export const preimage='71f9f68559621d7ee18a0a2a93229a2eddc42a81a7cad2e23039da21f00bc372';
const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error('mapping scan anchor '+a);return s.replace(a,()=>b)};
export function source(s:string):string{
 s=replace(s,' const declaredRoots = new Set<bigint>();',' const declaredRoots = new Set<bigint>(), mapOrdinals: number[] = [];');
 s=replace(s,'   if (graph.standard !== "IFC2X3" && (entity.name === "IFCMAPPEDITEM" || entity.name === "IFCREPRESENTATIONMAP")) return undefined;','   if (entity.name === "IFCMAPPEDITEM" || entity.name === "IFCREPRESENTATIONMAP") { if (graph.standard !== "IFC2X3") return undefined; mapOrdinals.push(i); }');
 s=replace(s,'    for (let i = 0; i < length; i++) {\n     const entity = graph.entity(i); if (!entity) return undefined;\n     if (entity.name === "IFCREPRESENTATIONMAP") {','    for (const i of mapOrdinals) {\n     const entity = graph.entity(i); if (!entity) return undefined;\n     if (entity.name === "IFCREPRESENTATIONMAP") {');
 s=replace(s,'  let retired = 0;\n  for (const lookup of [index, declaredRoots]) {','  let retired = 0;\n  while (mapOrdinals.length) { mapOrdinals.pop(); if (++retired % slice === 0) await hostContinuations.yieldContinuation(); }\n  for (const lookup of [index, declaredRoots]) {');
 return s;
}
export function update():string{const text=readFileSync(file,'utf8');if(createHash('sha256').update(text).digest('hex')!==preimage)throw Error('mapping scan preimage');return source(text)}
export function register():void{const text=update();plugin({name:'identity-map-scan',setup(builder){builder.onLoad({filter:/edition-worker\.ts$/},()=>({contents:text,loader:'ts',resolveDir:dirname(file)}))}})}
