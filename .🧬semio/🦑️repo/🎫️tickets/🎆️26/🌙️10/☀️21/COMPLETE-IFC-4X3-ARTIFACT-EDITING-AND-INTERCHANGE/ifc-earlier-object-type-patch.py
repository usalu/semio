from pathlib import Path
from difflib import unified_diff
import hashlib,json
T=Path(__file__).parent
pins=json.loads((T/'ifc-earlier-object-type-pins.json').read_text())
def rep(s,a,b,n=1):
 if s.count(a)!=n: raise ValueError(f'anchor expected {n}, found {s.count(a)}: {a}')
 return s.replace(a,b)
def owner(s,is4):
 s=rep(s,'field?:"description"','field?:"description"|"objectType"')
 s=rep(s,'field:"name"|"description"','field:"name"|"description"|"objectType"',3 if is4 else 4)
 s=rep(s,'field==="name"?"Name":"Description"','field==="name"?"Name":field==="description"?"Description":"ObjectType"')
 a='(field==="description"&&(names[0]!.attribute.typeExpr.kind!=="named"||names[0]!.attribute.typeExpr.name!=="IFCTEXT"))'
 b=a+'||(field==="objectType"&&(names[0]!.attribute.typeExpr.kind!=="named"||names[0]!.attribute.typeExpr.name!=="IFCLABEL"))'
 s=rep(s,a,b)
 if is4:
  s=rep(s,'type.width!==(field==="name"?255:null)','type.width!==(field==="description"?null:255)')
  s=rep(s,'field==="name"&&++count>255','field!=="description"&&++count>255')
  s=rep(s,'throw Error("ifc4.name.label")','throw Error(field==="objectType"?"ifc.object-type.invalid":"ifc4.name.label")')
 else:
  s=rep(s,'typeof value==="string"&&field==="description"','typeof value==="string"&&field!=="name"')
  s=rep(s,'throw Error("ifc2x3.description.invalid")','throw Error(field==="objectType"?"ifc.object-type.invalid":"ifc2x3.description.invalid")')
 prefix='Ifc4' if is4 else 'Ifc2x3'
 marker=f' setDescription(revision:string,id:bigint,value:string|null):{prefix}NameChange{{return this.#setText(revision,id,value,"description");}}'
 s=rep(s,marker,marker+f'\n setObjectType(revision:string,id:bigint,value:string|null):{prefix}NameChange{{this.#check(revision);if(value===null)throw Error("ifc.object-type.clear-unsupported");return this.#setText(revision,id,value,"objectType");}}')
 s=rep(s,'return field==="description"?{id,field,value}:{id,value};','return field!=="name"?{id,field,value}:{id,value};')
 s=rep(s,'return event.field==="description"?{id:event.id,field:event.field,value}:{id:event.id,value};','return event.field!=="name"?{id:event.id,field:event.field,value}:{id:event.id,value};',2)
 return s
def edit(name,s):
 if name=='edition.ts':
  s=rep(s,'descriptionOptional: boolean };','descriptionOptional: boolean; objectType?: string; objectTypeEditable: boolean };')
  s=rep(s,'{ kind: "setFileName"; value: string } | { kind: "undo" }','{ kind: "setObjectType"; id: bigint; value: string | null } | { kind: "setFileName"; value: string } | { kind: "undo" }')
  s=rep(s,'field?: "description"','field?: "description" | "objectType"')
 if name=='draft-replay.ts':
  a='    if (size === 3 && command.kind === "setDescription"'
  s=rep(s,a,'    if (size === 3 && command.kind === "setObjectType" && typeof command.id === "bigint" && command.id > 0n && typeof command.value === "string") return { kind: "setObjectType", id: command.id, value: command.value };\n'+a)
 if name=='edition-worker.ts':
  s=rep(s,'    setDescription(revision: string, id: bigint, value: string | null): EditionChange;','    setDescription(revision: string, id: bigint, value: string | null): EditionChange;\n    setObjectType(revision: string, id: bigint, value: string | null): EditionChange;')
  s=rep(s,'  if (edit.kind === "setDescription") {','  if (edit.kind === "setDescription" || edit.kind === "setObjectType") {\n    const objectType = edit.kind === "setObjectType";\n    if (objectType && edit.value === null) throw new Error("ifc.object-type.clear-unsupported");')
  s=rep(s,'throw new Error("ifc.description.exchange-length")','throw new Error(objectType ? "ifc.object-type.exchange-length" : "ifc.description.exchange-length")',2)
  s=rep(s,'      const encoded = writeIfcStepValue({kind:"string",value:edit.value});','      let encoded: string;\n      try { encoded = writeIfcStepValue({kind:"string",value:edit.value}); } catch (failure) { if (objectType) throw new Error("ifc.object-type.invalid"); throw failure; }')
  s=rep(s,'    return owner.setDescription(revision, edit.id, edit.value);','    return objectType ? owner.setObjectType(revision, edit.id, edit.value) : owner.setDescription(revision, edit.id, edit.value);')
  s=rep(s,'names: ReadonlyMap<bigint, string | null>, descriptions: ReadonlyMap<bigint, string | null>):','names: ReadonlyMap<bigint, string | null>, descriptions: ReadonlyMap<bigint, string | null>, objects: ReadonlyMap<bigint, string | null>):')
  s=rep(s,'if (!names.size && !descriptions.size)','if (!names.size && !descriptions.size && !objects.size)')
  s=rep(s,'(!names.has(row.id) && !descriptions.has(row.id))','(!names.has(row.id) && !descriptions.has(row.id) && !objects.has(row.id))')
  s=rep(s,'[["NAME", names], ["DESCRIPTION", descriptions]]','[["NAME", names], ["DESCRIPTION", descriptions], ["OBJECTTYPE", objects]]')
  s=rep(s,'  for (const id of descriptions.keys()) if (!seen.has(id)) throw new Error("edition.source-identity");','  for (const id of descriptions.keys()) if (!seen.has(id)) throw new Error("edition.source-identity");\n  for (const id of objects.keys()) if (!seen.has(id)) throw new Error("edition.source-identity");')
  s=rep(s,'  const descriptionChanges = new Map<bigint, string | null>();','  const descriptionChanges = new Map<bigint, string | null>();\n  const objectChanges = new Map<bigint, string | null>();')
  s=rep(s,'(applied.field === "description" ? descriptionChanges : nameChanges)','(applied.field === "objectType" ? objectChanges : applied.field === "description" ? descriptionChanges : nameChanges)')
  s=rep(s,'ifc4AttributeDeclarations, nameChanges, descriptionChanges),','ifc4AttributeDeclarations, nameChanges, descriptionChanges, objectChanges),')
  s=rep(s,'ifc2x3AttributeDeclarations, nameChanges, descriptionChanges),','ifc2x3AttributeDeclarations, nameChanges, descriptionChanges, objectChanges),')
  for args,kind,guard in [('entity.args','string','!entity.complex?.length && '),('entity.arguments','str','')]:
   anchor='        const desc = ds.length === 1 ? ds[0] : undefined, dv = desc && '+args+'[desc.slot];'
   extra='\n        const os = attributes.map((item, slot) => ({ item, slot })).filter(row => row.item.name === "ObjectType" && !row.item.derived && row.item.typeExpr.kind === "named" && row.item.typeExpr.name === "IFCLABEL");\n        const obj = os.length === 1 ? os[0] : undefined, ov = obj && '+args+'[obj.slot];'
   s=rep(s,anchor,anchor+extra)
   start=s.index(anchor);pos=s.index('        });',start)
   extra='          objectType: ov?.kind === "'+kind+'" ? ov.value : undefined, objectTypeEditable: '+guard+'!!obj && (ov?.kind === "'+kind+'" || (ov?.kind === "unset" && obj.item.optional)),\n'
   s=s[:pos]+extra+s[pos:]
  s=rep(s,'if (applied.field === "description") row.description = applied.value ?? undefined; else row.name = applied.value ?? undefined;','if (applied.field === "objectType") row.objectType = applied.value ?? undefined; else if (applied.field === "description") row.description = applied.value ?? undefined; else row.name = applied.value ?? undefined;')
 if name=='app.ts':
  s=rep(s,'editionName: "Name editing and Description editing"','editionName: "Name editing, Description and Object type editing"')
  s=rep(s,'editionName: "Namensbearbeitung und Beschreibungsbearbeitung"','editionName: "Bearbeitung von Name, Beschreibung und Objekttyp"')
  a='          entities.set(key, { id: row.id, globalId: row.globalId, typeName: row.typeName, typeProduct: false,\n            fields: new Map([["name", { index: -1, editable: row.editable, optional: row.optional, value: row.name }], ["description", { index: -1, editable: row.descriptionEditable, optional: row.descriptionOptional, value: row.description }]]),\n          });'
  b='          const fields = new Map<TextField, TextSlot>([["name", { index: -1, editable: row.editable, optional: row.optional, value: row.name }], ["description", { index: -1, editable: row.descriptionEditable, optional: row.descriptionOptional, value: row.description }]]);\n          if (row.objectTypeEditable) fields.set("objectType", { index: -1, editable: true, optional: false, value: row.objectType });\n          entities.set(key, { id: row.id, globalId: row.globalId, typeName: row.typeName, typeProduct: false, fields });'
  s=rep(s,a,b)
  s=rep(s,'field.value === "description" ? "setDescription" : "set"','field.value === "objectType" ? "setObjectType" : field.value === "description" ? "setDescription" : "set"')
  anchor='      else if (failure instanceof Error && failure.message === "ifc.description.exchange-length")'
  s=rep(s,anchor,'      else if (failure instanceof Error && (failure.message === "ifc.object-type.exchange-length" || failure.message === "ifc.object-type.invalid")) setStatus("error", locale === "de" ? "Der Objekttyp ist ungültig oder zu lang." : "Object type is invalid or too long.");\n'+anchor)
 return s
patch=[]
for path,digest in pins.items():
 p=Path(path);raw=p.read_bytes()
 if hashlib.sha256(raw).hexdigest()!=digest:raise ValueError(f'preimage changed: {path}')
 old=raw.decode();new=owner(old,'/4️⃣4/' in path) if p.name=='name-owner.ts' else edit(p.name,old)
 patch.extend(unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile='a/'+path,tofile='b/'+path))
(T/'ifc-earlier-object-type.patch').write_text(''.join(patch))
