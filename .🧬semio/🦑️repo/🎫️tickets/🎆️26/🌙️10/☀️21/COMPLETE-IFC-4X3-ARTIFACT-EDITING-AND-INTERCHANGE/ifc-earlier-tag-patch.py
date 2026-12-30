from pathlib import Path
from difflib import unified_diff
import hashlib,json
T=Path(__file__).parent
root=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards")
proto=root/"🔖️4x3/🪆️subsets/✳️any/🧪️prototype"
paths=[root/"4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts",root/"🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts",*(proto/n for n in ["edition.ts","draft-replay.ts","edition-worker.ts","app.ts"])]
pins=json.loads((T/"ifc-earlier-tag-pins.json").read_text())
def rep(s,a,b,n=1):
 if s.count(a)!=n:raise ValueError(f"anchor expected {n}, found {s.count(a)}: {a}")
 return s.replace(a,b)
def owner(s,is4):
 if is4:
  s=rep(s,'{ifc4AttributeDeclarations,ifc4ResolveType}','{ifc4AttributeDeclarations,ifc4ResolveType,ifc4IsSubtype}')
  s=rep(s,'if(entity.complex?.length)throw Error("ifc4.name.complex");','if(entity.complex?.length)throw Error("ifc4.name.complex");if(field==="tag"&&!ifc4IsSubtype(entity.name,"IFCELEMENT"))throw Error("ifc.tag.declaration");')
 else:
  s=rep(s,'{ifc2x3AttributeDeclarations}','{ifc2x3AttributeDeclarations,ifc2x3IsSubtype}')
  s=rep(s,'const entity=item.entities[0]!,attributes=','const entity=item.entities[0]!;if(field==="tag"&&!ifc2x3IsSubtype(entity.typeName,"IFCELEMENT"))throw Error("ifc.tag.declaration");const attributes=')
 s=rep(s,'field?:"description"|"objectType"','field?:"description"|"objectType"|"tag"')
 s=rep(s,'field:"name"|"description"|"objectType"','field:"name"|"description"|"objectType"|"tag"',3 if is4 else 4)
 s=rep(s,'field==="name"?"Name":field==="description"?"Description":"ObjectType"','field==="name"?"Name":field==="description"?"Description":field==="objectType"?"ObjectType":"Tag"')
 a='(field==="objectType"&&(names[0]!.attribute.typeExpr.kind!=="named"||names[0]!.attribute.typeExpr.name!=="IFCLABEL"))'
 s=rep(s,a,a+'||(field==="tag"&&(!names[0]!.attribute.optional||names[0]!.attribute.typeExpr.kind!=="named"||names[0]!.attribute.typeExpr.name!=="IFCIDENTIFIER"))')
 if is4:s=rep(s,'throw Error(field==="objectType"?"ifc.object-type.invalid":"ifc4.name.label")','throw Error(field==="tag"?"ifc.tag.invalid":field==="objectType"?"ifc.object-type.invalid":"ifc4.name.label")')
 else:s=rep(s,'throw Error(field==="objectType"?"ifc.object-type.invalid":"ifc2x3.description.invalid")','throw Error(field==="tag"?"ifc.tag.invalid":field==="objectType"?"ifc.object-type.invalid":"ifc2x3.description.invalid")')
 name="Ifc4" if is4 else "Ifc2x3"
 marker=f' setDescription(revision:string,id:bigint,value:string|null):{name}NameChange{{return this.#setText(revision,id,value,"description");}}'
 s=rep(s,marker,marker+f'\n setTag(revision:string,id:bigint,value:string|null):{name}NameChange{{return this.#setText(revision,id,value,"tag");}}')
 return s
def edit(n,s):
 if n=="edition.ts":
  s=rep(s,'objectTypeEditable: boolean };','objectTypeEditable: boolean; tag?: string; tagEditable: boolean };')
  s=rep(s,'{ kind: "setFileName"; value: string } | { kind: "undo" }','{ kind: "setTag"; id: bigint; value: string | null } | { kind: "setFileName"; value: string } | { kind: "undo" }')
  s=rep(s,'field?: "description" | "objectType"','field?: "description" | "objectType" | "tag"')
 if n=="draft-replay.ts":
  a='    if (size === 3 && command.kind === "setDescription"'
  s=rep(s,a,'    if (size === 3 && command.kind === "setTag" && typeof command.id === "bigint" && command.id > 0n && (typeof command.value === "string" || command.value === null)) return { kind: "setTag", id: command.id, value: command.value };\n'+a)
 if n=="edition-worker.ts":
  s=rep(s,'  if (edit.kind === "set") return owner.setName(revision, edit.id, edit.value);\n','')
  a='    setObjectType(revision: string, id: bigint, value: string | null): EditionChange;';s=rep(s,a,a+'\n    setTag(revision: string, id: bigint, value: string | null): EditionChange;')
  s=rep(s,'edit.kind === "setDescription" || edit.kind === "setObjectType"','edit.kind === "set" || edit.kind === "setDescription" || edit.kind === "setObjectType" || edit.kind === "setTag"')
  s=rep(s,'    const objectType = edit.kind === "setObjectType";','    const objectType = edit.kind === "setObjectType", tag = edit.kind === "setTag", name = edit.kind === "set";')
  s=rep(s,'objectType ? "ifc.object-type.exchange-length" : "ifc.description.exchange-length"','name ? "ifc.name.exchange-length" : tag ? "ifc.tag.exchange-length" : objectType ? "ifc.object-type.exchange-length" : "ifc.description.exchange-length"',2)
  s=rep(s,'if (objectType) throw new Error("ifc.object-type.invalid");','if (name) throw new Error("ifc.name.invalid"); if (tag) throw new Error("ifc.tag.invalid"); if (objectType) throw new Error("ifc.object-type.invalid");')
  s=rep(s,'return objectType ? owner.setObjectType(revision, edit.id, edit.value) : owner.setDescription(revision, edit.id, edit.value);','return name ? owner.setName(revision, edit.id, edit.value) : tag ? owner.setTag(revision, edit.id, edit.value) : objectType ? owner.setObjectType(revision, edit.id, edit.value) : owner.setDescription(revision, edit.id, edit.value);')
  s=rep(s,'objects: ReadonlyMap<bigint, string | null>):','objects: ReadonlyMap<bigint, string | null>, tags: ReadonlyMap<bigint, string | null>):')
  s=rep(s,'!names.size && !descriptions.size && !objects.size','!names.size && !descriptions.size && !objects.size && !tags.size')
  s=rep(s,'!names.has(row.id) && !descriptions.has(row.id) && !objects.has(row.id)','!names.has(row.id) && !descriptions.has(row.id) && !objects.has(row.id) && !tags.has(row.id)')
  s=rep(s,'["OBJECTTYPE", objects]]','["OBJECTTYPE", objects], ["TAG", tags]]')
  a='  for (const id of objects.keys()) if (!seen.has(id)) throw new Error("edition.source-identity");';s=rep(s,a,a+'\n  for (const id of tags.keys()) if (!seen.has(id)) throw new Error("edition.source-identity");')
  a='  const objectChanges = new Map<bigint, string | null>();';s=rep(s,a,a+'\n  const tagChanges = new Map<bigint, string | null>();')
  s=rep(s,'(applied.field === "objectType" ? objectChanges','(applied.field === "tag" ? tagChanges : applied.field === "objectType" ? objectChanges')
  s=rep(s,'nameChanges, descriptionChanges, objectChanges),','nameChanges, descriptionChanges, objectChanges, tagChanges),',2)
  for args,kind,guard in [("entity.args","string","!entity.complex?.length && ifc4IsSubtype(entity.name, \"IFCELEMENT\") && "),("entity.arguments","str","ifc2x3IsSubtype(entity.typeName, \"IFCELEMENT\") && ")]:
   anchor='        const obj = os.length === 1 ? os[0] : undefined, ov = obj && '+args+'[obj.slot];'
   extra='\n        const ts = attributes.map((item, slot) => ({ item, slot })).filter(row => row.item.name === "Tag" && !row.item.derived && row.item.optional && row.item.typeExpr.kind === "named" && row.item.typeExpr.name === "IFCIDENTIFIER");\n        const tag = ts.length === 1 ? ts[0] : undefined, tv = tag && '+args+'[tag.slot];'
   s=rep(s,anchor,anchor+extra);pos=s.index('        });',s.index(anchor));extra='          tag: tv?.kind === "'+kind+'" ? tv.value : undefined, tagEditable: '+guard+'!!tag && (tv?.kind === "'+kind+'" || tv?.kind === "unset"),\n';s=s[:pos]+extra+s[pos:]
  s=rep(s,'if (applied.field === "objectType") row.objectType','if (applied.field === "tag") row.tag = applied.value ?? undefined; else if (applied.field === "objectType") row.objectType')
 if n=="app.ts":
  a='      else if (failure instanceof Error && (failure.message === "ifc.object-type.exchange-length"'
  s=rep(s,a,'      else if (failure instanceof Error && (failure.message === "ifc.name.exchange-length" || failure.message === "ifc.name.invalid")) setStatus("error", locale === "de" ? "Der Name ist ungültig oder zu lang." : "Name is invalid or too long.");\n'+a)
  s=rep(s,'editionName: "Name editing, Description and Object type editing"','editionName: "Name, Description, Object type and Tag editing"')
  s=rep(s,'editionName: "Bearbeitung von Name, Beschreibung und Objekttyp"','editionName: "Bearbeitung von Name, Beschreibung, Objekttyp und Kennzeichen"')
  a='          if (row.objectTypeEditable) fields.set("objectType", { index: -1, editable: true, optional: false, value: row.objectType });';s=rep(s,a,a+'\n          if (row.tagEditable) fields.set("tag", { index: -1, editable: true, optional: true, value: row.tag });')
  s=rep(s,'field.value === "objectType" ? "setObjectType"','field.value === "tag" ? "setTag" : field.value === "objectType" ? "setObjectType"')
  a='      else if (failure instanceof Error && (failure.message === "ifc.object-type.exchange-length"'
  s=rep(s,a,'      else if (failure instanceof Error && (failure.message === "ifc.tag.exchange-length" || failure.message === "ifc.tag.invalid")) setStatus("error", locale === "de" ? "Das Kennzeichen ist ungültig oder zu lang." : "Tag is invalid or too long.");\n'+a)
 return s
patch=[]
for p in paths:
 raw=p.read_bytes();assert hashlib.sha256(raw).hexdigest()==pins[str(p)],p
 old=raw.decode();new=owner(old,"/4️⃣4/" in str(p)) if p.name=="name-owner.ts" else edit(p.name,old)
 patch.extend(unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile="a/"+str(p),tofile="b/"+str(p)))
(T/"ifc-earlier-tag.patch").write_text("".join(patch))
