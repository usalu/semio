import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
export const sourceFile=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/source-edits.ts");
export const preimage="884b8ce1d21cb55694e6e0b695f45d2a593ec8ff4adb83fa90cc6ef80d9174d0";
function replace(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error("unset source anchor: "+a.slice(0,100));return s.replace(a,b)}
export function unsetSource(s:string){
s=replace(s,`  if (plan.typedPropertySlots?.size) {
    const before = new Map<bigint, Map<number, IfcValue>>();`,`  const typedSlots = new Map(plan.typedPropertySlots);
  let discovery = 0;
  for (const event of active) {
    for (const change of [...event.diff.entities?.modified ?? [], ...event.inverse.entities?.modified ?? []]) {
      for (const entry of change.diff.args?.modified ?? []) {
        if (++discovery % 1024 === 0) await ifcCheckpoint(control, "source-property-unset", discovery, 0);
        const final = plan.entities.get(change.id)?.get(entry.index);
        if (final?.kind !== "unset" || entry.value.kind !== "typedValue") continue;
        const slots = new Set(typedSlots.get(change.id) ?? []);
        slots.add(entry.index);
        typedSlots.set(change.id, slots);
      }
    }
  }
  plan.typedPropertySlots = typedSlots;
  if (plan.typedPropertySlots?.size) {
    const before = new Map<bigint, Map<number, IfcValue>>();`);
s=replace(s,`        if (!kind || kind !== await sourceValueKind(replacement, reader.control, allowLabel)) return false;
        const original=expected?.get(slot);
        if(original){
          if (!equalIfcValue(before, original) || before.kind !== 'typedValue' || replacement.kind !== 'typedValue' || before.value.name !== replacement.value.name || before.value.items.length !== 1 || replacement.value.items.length !== 1)
              return false;
          if (!validateScalar ||
              !await validateScalar(before.value.name, before.value.items[0]!, reader.control) ||
              !await validateScalar(replacement.value.name, replacement.value.items[0]!, reader.control)) return false;
        }`,`        const original=expected?.get(slot);
        const replacementKind = await sourceValueKind(replacement, reader.control, allowLabel);
        if (original) {
          if (!equalIfcValue(before, original)) return false;
          if ((before.kind !== "unset" && before.kind !== "typedValue") ||
              (replacement.kind !== "unset" && replacement.kind !== "typedValue")) return false;
          if (before.kind === "typedValue" && replacement.kind === "typedValue" &&
              before.value.name !== replacement.value.name) return false;
          for (const value of [before, replacement]) {
            if (value.kind === "unset") continue;
            if (value.kind !== "typedValue" || value.value.items.length !== 1 ||
                !await sourceValueKind(value, reader.control, true) || !validateScalar ||
                !await validateScalar(value.value.name, value.value.items[0]!, reader.control)) return false;
          }
        } else if (!kind || kind !== replacementKind) return false;`);

s=replace(s,'const admittedSuffix = new WeakMap<SourcePlan, readonly IfcEntity[]>();','const admittedSuffix = new WeakMap<SourcePlan, readonly IfcEntity[]>();\nconst unsetRetypes = new WeakMap<SourcePlan, Map<bigint, Set<number>>>();');
s=replace(s,'  let discovery = 0;\n  for (const event of active) {','  let discovery = 0;\n  const unsetSeen = new Map<bigint, Set<number>>();\n  for (const event of active) {');
s=replace(s,'        const final = plan.entities.get(change.id)?.get(entry.index);\n        if (final?.kind !== "unset" || entry.value.kind !== "typedValue") continue;',`        const final = plan.entities.get(change.id)?.get(entry.index);
        if (final?.kind === "typedValue" && entry.value.kind === "unset" && event.diff.entities?.modified?.some(item => item === change)) {
          const slots = unsetSeen.get(change.id) ?? new Set<number>();
          slots.add(entry.index);
          unsetSeen.set(change.id, slots);
        }
        if (final?.kind !== "unset" || entry.value.kind !== "typedValue") continue;`);
s=replace(s,'  plan.typedPropertySlots = typedSlots;','  plan.typedPropertySlots = typedSlots;\n  unsetRetypes.set(plan, unsetSeen);');
s=replace(s,'expected?: ReadonlyMap<number, IfcValue>, validateScalar?: SourceScalarValidator): Promise<boolean>', 'expected?: ReadonlyMap<number, IfcValue>, validateScalar?: SourceScalarValidator, retyped?: ReadonlySet<number>): Promise<boolean>');
s=replace(s,'before.value.name !== replacement.value.name) return false;','before.value.name !== replacement.value.name && !retyped?.has(slot)) return false;');
s=replace(s,'requested.typedPropertySlots?.get(id), expected, validateScalar)) return;','requested.typedPropertySlots?.get(id), expected, validateScalar, unsetRetypes.get(requested)?.get(id))) return;');
s=replace(s,'  const result = { ...plan };\n  admittedSuffix.set(result, snapshot.entities.slice(start));','  const result = { ...plan };\n  const retypes = unsetRetypes.get(plan);\n  if (retypes) unsetRetypes.set(result, retypes);\n  admittedSuffix.set(result, snapshot.entities.slice(start));');
return s;
}
export function register(){const source=readFileSync(sourceFile,"utf8");if(createHash("sha256").update(source).digest("hex")!==preimage)throw Error("unset source preimage changed");const contents=unsetSource(source);plugin({name:"unset-source",setup(build){const filter=new RegExp("^"+sourceFile.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$");build.onLoad({filter},()=>({contents,loader:"ts",resolveDir:dirname(sourceFile)}));}})}
