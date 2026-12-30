from pathlib import Path
from difflib import unified_diff
import hashlib

PATH=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-worker.ts')
PIN='3ed8fd6ee5b9b748b9352544b6b790cf8827ce544442b72d5f32a00725b1f121'
def rep(s,a,b):
 if s.count(a)!=1: raise ValueError(f'anchor count {s.count(a)}: {a}')
 return s.replace(a,b,1)
data=PATH.read_bytes()
if hashlib.sha256(data).hexdigest()!=PIN: raise ValueError('worker preimage changed')
before=data.decode();s=before
s=rep(s,'import { exportEarlierIfcSource } from "./edition-source.ts";','import { exportEarlierIfcSource } from "./edition-source.ts";\nimport { writeIfcStepValue } from "../🚪️io/step-values.ts";')
s=rep(s,'    setFileName(revision: string, value: string): EditionChange;','    setDescription(revision: string, id: bigint, value: string | null): EditionChange;\n    setFileName(revision: string, value: string): EditionChange;')
s=rep(s,'  if (edit.kind === "setFileName")','  if (edit.kind === "setDescription") {\n    if (edit.value !== null) {\n      if (typeof edit.value !== "string" || edit.value.length > 32767) throw new Error("ifc.description.exchange-length");\n      const encoded = writeIfcStepValue({kind:"string",value:edit.value});\n      if (new TextEncoder().encode(encoded.slice(1, -1)).byteLength > 32767) throw new Error("ifc.description.exchange-length");\n    }\n    return owner.setDescription(revision, edit.id, edit.value);\n  }\n  if (edit.kind === "setFileName")')
start=s.index('function sourceSlots(');end=s.index('\nasync function open(',start)
s=s[:start]+'''function sourceSlots(count: number, rowAt: (index: number) => { id: bigint; typeName: string } | undefined,
  attributes: (typeName: string) => readonly { name: string; derived: boolean }[] | undefined,
  names: ReadonlyMap<bigint, string | null>, descriptions: ReadonlyMap<bigint, string | null>): Map<bigint, Map<number, IfcValue>> {
  const slots = new Map<bigint, Map<number, IfcValue>>(), seen = new Set<bigint>();
  if (!names.size && !descriptions.size) return slots;
  for (let index = 0; index < count; index++) {
    if (index % 1024 === 0) progress("edition-source-plan", index, count);
    const row = rowAt(index); if (!row || (!names.has(row.id) && !descriptions.has(row.id))) continue;
    if (seen.has(row.id)) throw new Error("edition.source-identity");
    seen.add(row.id);
    const fields = attributes(row.typeName) ?? [], values = new Map<number, IfcValue>();
    for (const [field, changes] of [["NAME", names], ["DESCRIPTION", descriptions]] as const) {
      if (!changes.has(row.id)) continue;
      const found = fields.map((item, index) => ({ item, index })).filter(item => item.item.name.toUpperCase() === field && !item.item.derived);
      if (found.length !== 1) throw new Error("edition.source-field");
      const value = changes.get(row.id)!;
      values.set(found[0]!.index, value === null ? { kind: "unset" } : { kind: "string", value });
    }
    slots.set(row.id, values);
  }
  for (const id of names.keys()) if (!seen.has(id)) throw new Error("edition.source-identity");
  for (const id of descriptions.keys()) if (!seen.has(id)) throw new Error("edition.source-identity");
  return slots;
}
''' + s[end:]
s=rep(s,'  const nameChanges = new Map<bigint, string | null>();','  const nameChanges = new Map<bigint, string | null>();\n  const descriptionChanges = new Map<bigint, string | null>();')
s=rep(s,'    else nameChanges.set(applied.id, applied.value);','    else (applied.field === "description" ? descriptionChanges : nameChanges).set(applied.id, applied.value);')
s=rep(s,'ifc4AttributeDeclarations, nameChanges),','ifc4AttributeDeclarations, nameChanges, descriptionChanges),')
s=rep(s,'ifc2x3AttributeDeclarations, nameChanges),','ifc2x3AttributeDeclarations, nameChanges, descriptionChanges),')
for typename,kind,args,complexguard in [('entity.name','string','entity.args','!entity.complex?.length && '),('entity.typeName','str','entity.arguments','')]:
 marker='        if (index >= 0) entities.push({\n'
 if typename=='entity.typeName':
  pos=s.index(marker,s.index('const model = decodeIfc2x3'))
 else: pos=s.index(marker,s.index('const model = decodeIfc4'))
 insertion='        const ds = attributes.map((item, slot) => ({ item, slot })).filter(row => row.item.name === "Description" && !row.item.derived);\n        const desc = ds.length === 1 ? ds[0] : undefined, dv = desc && '+args+'[desc.slot];\n'
 s=s[:pos]+insertion+s[pos:]
 begin=s.index(marker,pos+len(insertion)); finish=s.index('        });',begin)
 extra='          description: dv?.kind === "'+kind+'" ? dv.value : undefined, descriptionOptional: desc?.item.optional ?? false,\n          descriptionEditable: '+complexguard+'!!desc && (dv?.kind === "'+kind+'" || (dv?.kind === "unset" && desc.item.optional)),\n'
 s=s[:finish]+extra+s[finish:]
s=rep(s,'      if (row) row.name = applied.value ?? undefined;','      if (row) { if (applied.field === "description") row.description = applied.value ?? undefined; else row.name = applied.value ?? undefined; }')
patch=''.join(unified_diff(before.splitlines(keepends=True),s.splitlines(keepends=True),fromfile='a/'+str(PATH),tofile='b/'+str(PATH)))
(Path(__file__).parent/'ifc-earlier-description-worker.patch').write_text(patch)
