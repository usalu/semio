from pathlib import Path
from difflib import unified_diff
import hashlib,json
T=Path(__file__).parent
root=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards")
proto=root/"🔖️4x3/🪆️subsets/✳️any/🧪️prototype"
paths=[root/"4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts",root/"🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts",*(proto/n for n in ["edition.ts","draft-replay.ts","edition-worker.ts","app.ts"])]
pins=json.loads((T/"ifc-earlier-long-name-pins.json").read_text())
def rep(s,a,b,n=1):
 if s.count(a)!=n:raise ValueError(f"anchor expected {n}, found {s.count(a)}: {a}")
 return s.replace(a,b)
def owner(s,is4):
 s=rep(s,'field?:"description"|"objectType"|"tag"','field?:"description"|"objectType"|"tag"|"longName"')
 s=rep(s,'field:"name"|"description"|"objectType"|"tag"','field:"name"|"description"|"objectType"|"tag"|"longName"',3 if is4 else 4)
 target='entity.name' if is4 else 'entity.typeName';prefix='ifc4' if is4 else 'ifc2x3';spatial='IFCSPATIALELEMENT' if is4 else 'IFCSPATIALSTRUCTUREELEMENT'
 a=f'if(field==="tag"&&!{prefix}IsSubtype({target},"IFCELEMENT"))throw Error("ifc.tag.declaration");'
 s=rep(s,a,a+f'if(field==="longName"&&!{prefix}IsSubtype({target},"{spatial}"))throw Error("ifc.long-name.declaration");')
 s=rep(s,'field==="objectType"?"ObjectType":"Tag"','field==="objectType"?"ObjectType":field==="tag"?"Tag":"LongName"')
 a='(field==="tag"&&(!names[0]!.attribute.optional||names[0]!.attribute.typeExpr.kind!=="named"||names[0]!.attribute.typeExpr.name!=="IFCIDENTIFIER"))'
 s=rep(s,a,a+'||(field==="longName"&&(!names[0]!.attribute.optional||names[0]!.attribute.typeExpr.kind!=="named"||names[0]!.attribute.typeExpr.name!=="IFCLABEL"))')
 s=rep(s,'field==="tag"?"ifc.tag.invalid"','field==="longName"?"ifc.long-name.invalid":field==="tag"?"ifc.tag.invalid"')
 name='Ifc4' if is4 else 'Ifc2x3';a=f' setTag(revision:string,id:bigint,value:string|null):{name}NameChange{{return this.#setText(revision,id,value,"tag");}}';s=rep(s,a,a+f'\n setLongName(revision:string,id:bigint,value:string|null):{name}NameChange{{return this.#setText(revision,id,value,"longName");}}')
 return s
def edit(n,s):
 if n=="edition.ts":
  s=rep(s,'tagEditable: boolean };','tagEditable: boolean; longName?: string; longNameEditable: boolean };')
  s=rep(s,'{ kind: "setFileName"; value: string } | { kind: "undo" }','{ kind: "setLongName"; id: bigint; value: string | null } | { kind: "setFileName"; value: string } | { kind: "undo" }')
  s=rep(s,'field?: "description" | "objectType" | "tag"','field?: "description" | "objectType" | "tag" | "longName"')
 if n=="draft-replay.ts":
  a='    if (size === 3 && command.kind === "setTag"';s=rep(s,a,'    if (size === 3 && command.kind === "setLongName" && typeof command.id === "bigint" && command.id > 0n && (typeof command.value === "string" || command.value === null)) return { kind: "setLongName", id: command.id, value: command.value };\n'+a)
 if n=="edition-worker.ts":
  a='    setTag(revision: string, id: bigint, value: string | null): EditionChange;';s=rep(s,a,a+'\n    setLongName(revision: string, id: bigint, value: string | null): EditionChange;')
  s=rep(s,'edit.kind === "setObjectType" || edit.kind === "setTag"','edit.kind === "setObjectType" || edit.kind === "setTag" || edit.kind === "setLongName"')
  s=rep(s,'tag = edit.kind === "setTag", name = edit.kind === "set"','tag = edit.kind === "setTag", name = edit.kind === "set", longName = edit.kind === "setLongName"')
  s=rep(s,'name ? "ifc.name.exchange-length" : tag ?', 'longName ? "ifc.long-name.exchange-length" : name ? "ifc.name.exchange-length" : tag ?',2)
  s=rep(s,'if (name) throw new Error("ifc.name.invalid");','if (longName) throw new Error("ifc.long-name.invalid"); if (name) throw new Error("ifc.name.invalid");')
  s=rep(s,'return name ? owner.setName(revision, edit.id, edit.value) : tag ?', 'return longName ? owner.setLongName(revision, edit.id, edit.value) : name ? owner.setName(revision, edit.id, edit.value) : tag ?')
  s=rep(s,'tags: ReadonlyMap<bigint, string | null>):','tags: ReadonlyMap<bigint, string | null>, longNames: ReadonlyMap<bigint, string | null>):')
  s=rep(s,'!names.size && !descriptions.size && !objects.size && !tags.size','!names.size && !descriptions.size && !objects.size && !tags.size && !longNames.size')
  s=rep(s,'!objects.has(row.id) && !tags.has(row.id)','!objects.has(row.id) && !tags.has(row.id) && !longNames.has(row.id)')
  s=rep(s,'["TAG", tags]]','["TAG", tags], ["LONGNAME", longNames]]')
  a='  for (const id of tags.keys()) if (!seen.has(id)) throw new Error("edition.source-identity");';s=rep(s,a,a+'\n  for (const id of longNames.keys()) if (!seen.has(id)) throw new Error("edition.source-identity");')
  a='  const tagChanges = new Map<bigint, string | null>();';s=rep(s,a,a+'\n  const longNameChanges = new Map<bigint, string | null>();')
  s=rep(s,'(applied.field === "tag" ? tagChanges','(applied.field === "longName" ? longNameChanges : applied.field === "tag" ? tagChanges')
  s=rep(s,'nameChanges, descriptionChanges, objectChanges, tagChanges),','nameChanges, descriptionChanges, objectChanges, tagChanges, longNameChanges),',2)
  for args,kind,guard in [("entity.args","string",'!entity.complex?.length && ifc4IsSubtype(entity.name, "IFCSPATIALELEMENT") && '),("entity.arguments","str",'ifc2x3IsSubtype(entity.typeName, "IFCSPATIALSTRUCTUREELEMENT") && ')]:
   a='        const tag = ts.length === 1 ? ts[0] : undefined, tv = tag && '+args+'[tag.slot];'
   extra='\n        const ls = attributes.map((item, slot) => ({ item, slot })).filter(row => row.item.name === "LongName" && !row.item.derived && row.item.optional && row.item.typeExpr.kind === "named" && row.item.typeExpr.name === "IFCLABEL");\n        const ln = ls.length === 1 ? ls[0] : undefined, lv = ln && '+args+'[ln.slot];';s=rep(s,a,a+extra)
   pos=s.index('        });',s.index(a));extra='          longName: lv?.kind === "'+kind+'" ? lv.value : undefined, longNameEditable: '+guard+'!!ln && (lv?.kind === "'+kind+'" || lv?.kind === "unset"),\n';s=s[:pos]+extra+s[pos:]
  s=rep(s,'if (applied.field === "tag") row.tag','if (applied.field === "longName") row.longName = applied.value ?? undefined; else if (applied.field === "tag") row.tag')
 if n=="app.ts":
  s=rep(s,'objectType: "Object type", tag: "Tag",','objectType: "Object type", tag: "Tag", longName: "Long name",')
  s=rep(s,'objectType: "Objekttyp", tag: "Kennzeichen",','objectType: "Objekttyp", tag: "Kennzeichen", longName: "Langname",')
  s=rep(s,'type TextField = "name" | "description" | "objectType" | "tag";','type TextField = "name" | "description" | "objectType" | "tag" | "longName";')
  a='      else if (failure instanceof Error && (failure.message === "ifc.tag.exchange-length"';s=rep(s,a,'      else if (failure instanceof Error && (failure.message === "ifc.long-name.exchange-length" || failure.message === "ifc.long-name.invalid")) setStatus("error", locale === "de" ? "Der Langname ist ungültig oder zu lang." : "Long name is invalid or too long.");\n'+a)
  a='          if (row.tagEditable) fields.set("tag", { index: -1, editable: true, optional: true, value: row.tag });';s=rep(s,a,a+'\n          if (row.longNameEditable) fields.set("longName", { index: -1, editable: true, optional: true, value: row.longName });')
  s=rep(s,'field.value === "tag" ? "setTag"','field.value === "longName" ? "setLongName" : field.value === "tag" ? "setTag"')
 return s
patch=[]
for p in paths:
 raw=p.read_bytes();assert hashlib.sha256(raw).hexdigest()==pins[str(p)],p
 old=raw.decode();new=owner(old,"/4️⃣4/" in str(p)) if p.name=="name-owner.ts" else edit(p.name,old)
 patch.extend(unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile="a/"+str(p),tofile="b/"+str(p)))
(T/"ifc-earlier-long-name.patch").write_text("".join(patch))
