from pathlib import Path
from difflib import unified_diff
import hashlib

ROOT=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype")
TICKET=Path(__file__).parent
PIN={"edition.ts":"c3d3900a6d6d627883cc323a75b97967b8d64abb8ea6318984e4ece0ba7231f8","app.ts":"e214efdb58b091b9c549ee46c43c1c8795ce49fe0025de9e72f3e7b5d0f76d32","draft-replay.ts":"fb0e055f43dba79146616ef198f9f2208708c6f42bfc6ceb6e86764fd0dc000d"}
def rep(s,a,b):
 if s.count(a)!=1: raise ValueError(f"anchor count {s.count(a)}: {a}")
 return s.replace(a,b,1)
def edit(name,s):
 if name=="edition.ts":
  s=rep(s,'optional: boolean };','optional: boolean; description?: string; descriptionEditable: boolean; descriptionOptional: boolean };')
  s=rep(s,'{ kind: "setFileName"; value: string } | { kind: "undo" }','{ kind: "setDescription"; id: bigint; value: string | null } | { kind: "setFileName"; value: string } | { kind: "undo" }')
  s=rep(s,'{ id: bigint; value: string | null } | { kind: "header"','{ id: bigint; value: string | null; field?: "description" } | { kind: "header"')
 if name=="draft-replay.ts":
  a='    if (size === 3 && command.kind === "set"'
  s=rep(s,a,'    if (size === 3 && command.kind === "setDescription" && typeof command.id === "bigint" && command.id > 0n && (typeof command.value === "string" || command.value === null)) return { kind: "setDescription", id: command.id, value: command.value };\n'+a)
 if name=="app.ts":
  s=rep(s,'editionName: "Name editing"','editionName: "Name editing and Description editing"')
  s=rep(s,'editionName: "Namensbearbeitung"','editionName: "Namensbearbeitung und Beschreibungsbearbeitung"')
  s=rep(s,'fields: new Map([["name", { index: -1, editable: row.editable, optional: row.optional, value: row.name }]]),','fields: new Map([["name", { index: -1, editable: row.editable, optional: row.optional, value: row.name }], ["description", { index: -1, editable: row.descriptionEditable, optional: row.descriptionOptional, value: row.description }]]),')
  s=rep(s,'const slot = current.entities.get(String(change.id))?.fields.get("name");','const slot = current.entities.get(String(change.id))?.fields.get(change.field ?? "name");')
  s=rep(s,'const change = await source.session.edit({ kind: "set", id: selected.id, value: value.kind === "string" ? value.value : null }, control);','const change = await source.session.edit({ kind: field.value === "description" ? "setDescription" : "set", id: selected.id, value: value.kind === "string" ? value.value : null }, control);')
 return s
patch=[]
for name,digest in PIN.items():
 path=ROOT/name; data=path.read_bytes()
 if hashlib.sha256(data).hexdigest()!=digest: raise ValueError(f"preimage changed: {path}")
 before=data.decode("utf8"); after=edit(name,before)
 patch.extend(unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile="a/"+str(path),tofile="b/"+str(path)))
(TICKET/"ifc-earlier-description-shell.patch").write_text("".join(patch))
