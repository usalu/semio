import json,sys,re
ROOT="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/"
F="f64";S="string";B="bool"
def st(*fields): return ("struct",list(fields))
def en(*v): return ("enum",list(v))
def un(tag,*variants): return ("union",tag,list(variants))
T={
"Process3dPose":st(("position","[f64;3]"),("axis","[f64;3]"),("angle",F)),
"Process3dCatalogText":st(("en",S),("de",S)),
"Process3dStockQuantity":en("width","depth","height","maxDimension","minDimension"),
"Process3dParameterUnit":en("length","angle","count","ratio","duration"),
"Process3dPlacementQuantity":en("edgeDistance"),
"Process3dComparison":en("atLeast","atMost"),
"Process3dRuleSeverity":en("error","warning"),
"Process3dRuleOperand":un("operand",("stock",[("quantity","Process3dStockQuantity")]),("parameter",[("id",S)]),("placement",[("quantity","Process3dPlacementQuantity")]),("constant",[("value",F)])),
"Process3dCapabilityRule":st(("id",S),("left","Process3dRuleOperand"),("comparison","Process3dComparison"),("right","Process3dRuleOperand"),("factor",F),("margin",F),("severity","Process3dRuleSeverity"),("message","Process3dCatalogText")),
"Process3dMeasureRecipe":un("recipe",("discCut",[("diameter",S),("kerf",S)]),("bladeCut",[("kerf",S),("length",S),("depth",S)]),("pocketCut",[("diameter",S),("depth",S)]),("slotCut",[("width",S),("length",S),("depth",S)]),("sphereCut",[("radius",S)]),("boreDrill",[("radius",S),("depth",S)]),("cylinderAttach",[("radius",S),("length",S)]),("boxAttach",[("width",S),("depth",S),("height",S)]),("sphereAttach",[("radius",S)])),
"Process3dCapabilityParameter":st(("id",S),("label","Process3dCatalogText"),("value",F),("unit","Process3dParameterUnit"),("min",F),("max",F),("step",F)),
"Process3dCapabilityDuration":st(("setupSeconds",F),("secondsPerCubicMeter",F)),
"Process3dCapability":st(("id",S),("label","Process3dCatalogText"),("description","Process3dCatalogText"),("iconId",S),("recipe","Process3dMeasureRecipe"),("parameters","[Process3dCapabilityParameter]"),("rules","[Process3dCapabilityRule]"),("duration","Process3dCapabilityDuration")),
"Process3dWorkshopMachine":st(("id",S),("label","Process3dCatalogText"),("description","Process3dCatalogText"),("iconId",S),("catalogId","?"+S),("capabilities","[Process3dCapability]")),
"Process3dWorkshop":st(("machines","[Process3dWorkshopMachine]")),
"Process3dWorkingSolid":un("kind",("box",[("width",F),("depth",F),("height",F)]),("cylinder",[("radius",F),("height",F)]),("sphere",[("radius",F)]),("importedMesh",[("meshUrl",S)]),("importedSolid",[("brepPack",S)]),("reference",[("referenceId",S)])),
"Process3dStock":st(("id",S),("label",S),("solid","Process3dWorkingSolid"),("pose","Process3dPose")),
"Process3dStepOrigin":st(("machineId",S),("capabilityId",S)),
"Process3dMeasure":un("measure",("cut",[("tool","Process3dWorkingSolid"),("pose","Process3dPose")]),("drill",[("radius",F),("depth",F),("pose","Process3dPose")]),("attach",[("component","Process3dWorkingSolid"),("pose","Process3dPose")])),
"Process3dStep":st(("id",S),("label",S),("input",S),("enabled",B),("origin","?Process3dStepOrigin"),("measure","Process3dMeasure")),
"ArtifactDialect":st(("artifactKind",S),("standard",S),("subset",S)),
"ArtifactRef":st(("artifactId",S),("dialect","ArtifactDialect")),
"ArtifactChildHandle":st(("childId",S),("target","ArtifactRef")),
}
ROOTF=[("workshop","Process3dWorkshop"),("stockId",S),("stockLabel",S),("stockPose","Process3dPose"),("stockPayload","Process3dStock"),("stockSolid","ArtifactChildHandle"),("steps","ArtifactChildHandle"),("stepPayloads","[Process3dStep]"),("toolSolids","[ArtifactChildHandle]")]
CHILD={"stockSolid","steps","toolSolids"}
def snake(n): return re.sub(r'([A-Z])',lambda m:"_"+m.group(1).lower(),n)
def js(t,defs_prefix="#/$defs/"):
    opt=False
    if t.startswith("?"): t=t[1:]
    if t=="[f64;3]": return {"type":"array","items":{"type":"number"},"minItems":3,"maxItems":3}
    if t.startswith("["): return {"type":"array","items":js(t[1:-1],defs_prefix)}
    if t==S: return {"type":"string"}
    if t==B: return {"type":"boolean"}
    if t==F: return {"type":"number"}
    return {"$ref":defs_prefix+t}
def jdef(name):
    d=T[name]
    if d[0]=="enum": return {"title":name,"type":"string","enum":d[1]}
    if d[0]=="struct":
        return {"title":name,"type":"object","additionalProperties":False,"required":[f for f,t in d[1] if not t.startswith("?")],"properties":{f:js(t) for f,t in d[1]}}
    tag,vs=d[1],d[2]
    return {"title":name,"oneOf":[{"type":"object","additionalProperties":False,"required":[tag]+[f for f,_ in fs],"properties":{tag:{"const":v},**{f:js(t) for f,t in fs}}} for v,fs in vs]}
defs={"Binary64Word":{"title":"Binary64Word","type":"number","description":"IEEE 754 binary64 scalar; the canonical JSON number carries the exact word."}}
for n in T: defs[n]=jdef(n)
def rootschema(id_,title,ref_prefix):
    props={}
    for f,t in ROOTF:
        p=js(t,ref_prefix); p["x-semio-state"]="artifact"
        if f in CHILD: p["x-semio-child"]="s.stdio.semio"
        props[f]=p
    return {"$schema":"http://json-schema.org/draft-07/schema#","$id":id_,"title":title,"type":"object","additionalProperties":False,"required":[f for f,_ in ROOTF],"properties":props}
import re
def jsonfile(p,o):
    t=json.dumps(o,ensure_ascii=False,indent=2)
    t=re.sub(r'\[\n\s+((?:"[^"\n]*",?\n\s*)+)\]',lambda m:"["+", ".join(x.strip().rstrip(",") for x in m.group(1).strip().split("\n"))+"]",t)
    open(p,"w").write(t+"\n")
base="https://json.schemas.assets.semio-tech.com/s/process/process3d/"
art=rootschema(base+"artifact.json","Process3dArtifact","#/$defs/"); art["$defs"]=defs
jsonfile(ROOT+"🔣️.json",art)
snap=rootschema(base+"snapshot.json","Process3dSnapshot",base+"artifact.json#/$defs/")
jsonfile(ROOT+"📸️snapshot/🔣️.json",snap)
# proto
def pt(t):
    if t.startswith("?"): t=t[1:]
    if t=="[f64;3]": return "repeated double"
    if t.startswith("["): return "repeated "+pt(t[1:-1])
    return {S:"string",B:"bool",F:"double"}.get(t,t)
def pmsg(name):
    d=T[name]
    if d[0]=="enum":
        pre=snake(name).upper().lstrip("_")
        lines=[f"enum {name} {{",f"  {pre}_UNSPECIFIED = 0;"]
        for i,v in enumerate(d[1],1): lines.append(f"  {pre}_{snake(v).upper()} = {i};")
        return "\n".join(lines+["}"])
    if d[0]=="struct":
        lines=[f"message {name} {{"]
        for i,(f,t) in enumerate(d[1],1):
            o="optional " if t.startswith("?") else ""
            lines.append(f"  {o}{pt(t)} {snake(f)} = {i};")
        return "\n".join(lines+["}"])
    tag,vs=d[1],d[2]
    lines=[f"message {name} {{","  oneof "+snake(tag)+" {"]
    n=1
    subs=[]
    for v,fs in vs:
        vn=name+v[0].upper()+v[1:]
        lines.append(f"    {vn} {snake(v)} = {n};");n+=1
        subs.append("message "+vn+" { "+" ".join(f"{pt(t)} {snake(f)} = {i};" for i,(f,t) in enumerate(fs,1))+" }")
    lines+=["  }","}"]
    return "\n".join(lines+subs)
def proto(pkg,title,desc):
    out=['syntax = "proto3";',f"package {pkg};","",f"// {desc}","",f"message {title} {{"]
    for i,(f,t) in enumerate(ROOTF,1):
        c="  // @state artifact"+(' @child(kind: "s.stdio.semio")' if f in CHILD else "")
        out+=[c,f"  {pt(t)} {snake(f)} = {i};"]
    out.append("}")
    out.append("")
    out+=[pmsg(n)+"\n" for n in T]
    return "\n".join(out)
# graphql
def gt(t):
    opt=t.startswith("?")
    if opt: t=t[1:]
    if t=="[f64;3]": r="[Binary64Word!]!"
    elif t.startswith("["): r="["+gt(t[1:-1])+"]!"
    else: r={S:"String!",B:"Boolean!",F:"Binary64Word!"}.get(t,t+"!")
    return r[:-1] if opt else r
def gmsg(name):
    d=T[name]
    if d[0]=="enum": return f"enum {name} {{ "+" ".join(snake(v).upper() for v in d[1])+" }"
    if d[0]=="struct": return f"type {name} {{\n"+"\n".join(f"  {f}: {gt(t)}" for f,t in d[1])+"\n}"
    tag,vs=d[1],d[2]
    names=[name+v[0].upper()+v[1:] for v,_ in vs]
    out=[f"union {name} = "+" | ".join(names)]
    for (v,fs),vn in zip(vs,names): out.append(f"type {vn} {{ {tag}: String! "+" ".join(f"{f}: {gt(t)}" for f,t in fs)+" }")
    return "\n".join(out)
def graphql(title,desc):
    out=[f"# {desc}","","scalar Binary64Word","",f"type {title} {{"]
    for f,t in ROOTF:
        out.append(f"  {f}: {gt(t)} @state(class: ARTIFACT)"+(' @child(kind: "s.stdio.semio")' if f in CHILD else ""))
    out+=["}",""]+[gmsg(n)+"\n" for n in T]
    return "\n".join(out)
open(ROOT+"🛰️.proto","w").write(proto("semio.s.process.process3d.artifact","Process3dArtifact","🧬️ Process3d artifact schema — every field with its state class."))
open(ROOT+"📸️snapshot/🛰️.proto","w").write(proto("semio.s.process.process3d.snapshot","Process3dSnapshot","🧬️ Process3d snapshot schema — artifact-lane fields only."))
open(ROOT+"🔗️.graphql","w").write(graphql("Process3dArtifact","🧬️ Process3d artifact schema — every field with its state class."))
open(ROOT+"📸️snapshot/🔗️.graphql","w").write(graphql("Process3dSnapshot","🧬️ Process3d snapshot schema — artifact-lane fields only."))
