import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {plugin} from 'bun';
export const file=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-worker.ts');
export const preimage='657bff5bc6c60f37dc38e1bb122b802faa4ad41f1a54f144c78b32cb97fd1fb6';
const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error('identity measurement anchor '+a);return s.replace(a,()=>b)};
export function source(s:string):string{
 s=replace(s,'import { decodeIfc2x3 } from "../../../../🔖️2x3/🪆️subsets/🧱️base/🚪️io/🟦️.ts";','import { decodeIfc2x3 } from "../../../../🔖️2x3/🪆️subsets/🧱️base/🚪️io/🟦️.ts";\nimport type { Part21Value } from "../../../../🔖️2x3/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/🟦️.ts";');
 s=replace(s,'   if (entity.name === "IFCMAPPEDITEM" || entity.name === "IFCREPRESENTATIONMAP") return undefined;','   if (graph.standard !== "IFC2X3" && (entity.name === "IFCMAPPEDITEM" || entity.name === "IFCREPRESENTATIONMAP")) return undefined;');
 const anchor='  let shapeRoot: bigint | undefined;';
 const code=`  if (graph.standard === "IFC2X3") {
   if (!(graph instanceof Ifc2x3GeometryGraph)) return undefined;
   const lookup = (id: bigint | undefined) => id === undefined ? undefined : graph.entity(index.get(id) ?? -1);
   const reference = (value: V | undefined) => graph.values.reference(value);
   const unset = (value: V | undefined) => value !== undefined && graph.values.unset(value);
   const exactIdentity = (value: V | undefined, expected: 0 | 1): boolean => {
    const raw = value as unknown as Part21Value | undefined;
    if (raw?.kind === "int") return raw.value === BigInt(expected);
    if (raw?.kind !== "real") return false;
    const decimal = raw.value, coefficient = decimal.coefficient, exponent = decimal.exponent ?? 0;
    if (typeof coefficient !== "string" || coefficient.length < 1 || coefficient.length > 4096 || !/^\\d+$/.test(coefficient) || !Number.isSafeInteger(decimal.scale) || decimal.scale < 0 || !Number.isSafeInteger(exponent)) return false;
    if (expected === 0) return /^0+$/.test(coefficient);
    const digits = coefficient.replace(/^0+/, "");
    return !decimal.negative && /^10*$/.test(digits) && exponent - decimal.scale + digits.length - 1 === 0;
   };
   const zeroPoint = (id: bigint | undefined): boolean => {
    const point = lookup(id), coordinates = graph.values.aggregate(point?.args[0]);
    return !!point && point.constituentCount === 1 && point.name === "IFCCARTESIANPOINT" && point.args.length === 1 && !!coordinates && coordinates.length === 3 && coordinates.every(value => exactIdentity(value, 0));
   };
   const maps = new Map<bigint, bigint[]>(), states = new Map<bigint, number>();
   let mappingWork = 0; const mappingLimit = Math.min(length * 64 + 256, DEFAULT_LENGTH_UNIT_LIMITS.references);
   try {
    for (let i = 0; i < length; i++) {
     const entity = graph.entity(i); if (!entity) return undefined;
     if (entity.name === "IFCREPRESENTATIONMAP") {
      if (entity.constituentCount !== 1 || entity.args.length !== 2) return undefined;
      const axis = lookup(reference(entity.args[0])), representation = lookup(reference(entity.args[1]));
      if (!axis || axis.constituentCount !== 1 || axis.name !== "IFCAXIS2PLACEMENT3D" || axis.args.length !== 3 || !zeroPoint(reference(axis.args[0])) || !unset(axis.args[1]) || !unset(axis.args[2]) || !representation || representation.constituentCount !== 1 || !["IFCSHAPEREPRESENTATION", "IFCSHAPEMODEL"].includes(representation.name)) return undefined;
      const items = graph.values.aggregate(representation.args[3]); if (!items?.length) return undefined;
      const children: bigint[] = [];
      for (const value of items) {
       if (++mappingWork > mappingLimit) return undefined;
       const child = lookup(reference(value)); if (!child || child.constituentCount !== 1) return undefined;
       if (child.name === "IFCMAPPEDITEM") { const id = reference(child.args[0]); if (id === undefined) return undefined; children.push(id); }
       const pending = checkpoint(); if (pending) await pending;
      }
      maps.set(entity.id, children);
     } else if (entity.name === "IFCMAPPEDITEM") {
      if (entity.constituentCount !== 1 || entity.args.length !== 2) return undefined;
      const map = lookup(reference(entity.args[0])), target = lookup(reference(entity.args[1]));
      if (!map || map.constituentCount !== 1 || map.name !== "IFCREPRESENTATIONMAP" || !target || target.constituentCount !== 1 || target.name !== "IFCCARTESIANTRANSFORMATIONOPERATOR3D" || target.args.length !== 5 || !unset(target.args[0]) || !unset(target.args[1]) || !zeroPoint(reference(target.args[2])) || !(unset(target.args[3]) || exactIdentity(target.args[3], 1)) || !unset(target.args[4])) return undefined;
     }
     const pending = checkpoint(); if (pending) await pending;
    }
    for (const root of maps.keys()) {
     if (states.get(root) === 2) continue;
     const stack: {id: bigint; next: number}[] = [{id: root, next: 0}]; states.set(root, 1);
     while (stack.length) {
      if (++mappingWork > mappingLimit || stack.length > DEFAULT_LENGTH_UNIT_LIMITS.depth) return undefined;
      const top = stack[stack.length - 1]!, children = maps.get(top.id); if (!children) return undefined;
      if (top.next === children.length) { states.set(top.id, 2); stack.pop(); }
      else { const child = children[top.next++]!, state = states.get(child); if (state === 1 || !maps.has(child)) return undefined; if (state !== 2) { states.set(child, 1); stack.push({id: child, next: 0}); } }
      const pending = checkpoint(); if (pending) await pending;
     }
    }
   } finally {
    for (const lookup of [maps, states]) for (const id of lookup.keys()) { lookup.delete(id); if (++mappingWork % slice === 0) await hostContinuations.yieldContinuation(); }
   }
  }
`;
 return replace(s,anchor,code+anchor);
}
export function update():string{const text=readFileSync(file,'utf8');if(createHash('sha256').update(text).digest('hex')!==preimage)throw Error('identity measurement preimage');return source(text)}
export function register():void{const text=update();plugin({name:'identity-map-measurement',setup(builder){builder.onLoad({filter:/edition-worker\.ts$/},()=>({contents:text,loader:'ts',resolveDir:dirname(file)}))}})}
