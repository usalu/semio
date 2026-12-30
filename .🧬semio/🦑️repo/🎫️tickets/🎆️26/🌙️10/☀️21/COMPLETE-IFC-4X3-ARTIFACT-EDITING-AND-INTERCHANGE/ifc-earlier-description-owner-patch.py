from pathlib import Path
from difflib import unified_diff
import hashlib

ROOT = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards")
TICKET = Path(__file__).parent
sources = [
 (ROOT / "4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts", "09b9b38ac6f9b939665029e9077ec4a6e6eaa92cbd4d733853bc517a7e285f7a", True),
 (ROOT / "🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts", "0da92dffbbe026a098b9bd2743e778670a21ce5df24f888ef4839bb6baa7bd59", False),
]

def replace(text, old, new):
 if text.count(old) != 1:
  raise ValueError(f"expected one anchor, found {text.count(old)}: {old}")
 return text.replace(old, new, 1)

def transform(text, is4):
 text = replace(text, "{id:bigint;value:string|null}", "{id:bigint;value:string|null;field?:\"description\"}")
 text = replace(text, 'interface NameEvent {kind:"entity";id:bigint;', 'interface NameEvent {kind:"entity";id:bigint;field:"name"|"description";')
 text = replace(text, '#location(id:bigint){', '#location(id:bigint,field:"name"|"description"="name"){')
 text = replace(text, 'row.attribute.name==="Name"', 'row.attribute.name===(field==="name"?"Name":"Description")')
 text = replace(text, 'if(names.length!==1||names[0]!.attribute.derived)', 'if(names.length!==1||names[0]!.attribute.derived||(field==="description"&&(names[0]!.attribute.typeExpr.kind!=="named"||names[0]!.attribute.typeExpr.name!=="IFCTEXT")))')
 if is4:
  text = replace(text, 'type.width!==255', 'type.width!==(field==="name"?255:null)')
  text = replace(text, 'this.#location(event.id),expected', 'this.#location(event.id,event.field),expected')
 else:
  text = replace(text, '#apply(id:bigint,expected:NameValue,next:NameValue):void{const where=this.#location(id);', '#apply(id:bigint,expected:NameValue,next:NameValue,field:"name"|"description"):void{const where=this.#location(id,field);')
  text = replace(text, 'this.#apply(event.id,event.after,event.before)', 'this.#apply(event.id,event.after,event.before,event.field)')
  text = replace(text, 'this.#apply(event.id,event.before,event.after)', 'this.#apply(event.id,event.before,event.after,event.field)')
 prefix = 'Ifc4' if is4 else 'Ifc2x3'
 start = f' setName(revision:string,id:bigint,value:string|null):{prefix}NameChange{{'
 replacement = f' setName(revision:string,id:bigint,value:string|null):{prefix}NameChange{{return this.#setText(revision,id,value,"name");}}\n setDescription(revision:string,id:bigint,value:string|null):{prefix}NameChange{{return this.#setText(revision,id,value,"description");}}\n #setText(revision:string,id:bigint,value:string|null,field:"name"|"description"):{prefix}NameChange{{'
 text = replace(text, start, replacement)
 text = replace(text, 'const where=this.#location(id)', 'const where=this.#location(id,field)')
 if is4:
  text = replace(text, 'if(++count>255||', 'if((field==="name"&&++count>255)||')
  text = replace(text, 'event:NameEvent={kind:"entity",id,before,after,forward,inverse}', 'event:NameEvent={kind:"entity",id,field,before,after,forward,inverse}')
 else:
  text = replace(text, 'const where=this.#location(id,field),before=structuredClone', 'if(typeof value==="string"&&field==="description"){for(const char of value){const c=char.codePointAt(0)!;if(c>=0xd800&&c<=0xdfff)throw Error("ifc2x3.description.invalid");}}const where=this.#location(id,field),before=structuredClone')
  text = replace(text, 'this.#apply(id,before,after);this.#undo.push({kind:"entity",id,before,after})', 'this.#apply(id,before,after,field);this.#undo.push({kind:"entity",id,field,before,after})')
 text = replace(text, 'this.#redo=[];return{id,value};}', 'this.#redo=[];return field==="description"?{id,field,value}:{id,value};}')
 for which in ('before','after'):
  kind='string' if is4 else 'str'
  old=f'return{{id:event.id,value:event.{which}.kind==="{kind}"?event.{which}.value:null}};'
  new=f'const value=event.{which}.kind==="{kind}"?event.{which}.value:null;return event.field==="description"?{{id:event.id,field:event.field,value}}:{{id:event.id,value}};'
  text=replace(text,old,new)
 return text

patch=[]
for path, digest, is4 in sources:
 data=path.read_bytes()
 if hashlib.sha256(data).hexdigest()!=digest: raise ValueError(f"preimage changed: {path}")
 before=data.decode("utf8")
 after=transform(before,is4)
 patch.extend(unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile="a/"+str(path),tofile="b/"+str(path)))
(TICKET / "ifc-earlier-description-owner.patch").write_text("".join(patch))
