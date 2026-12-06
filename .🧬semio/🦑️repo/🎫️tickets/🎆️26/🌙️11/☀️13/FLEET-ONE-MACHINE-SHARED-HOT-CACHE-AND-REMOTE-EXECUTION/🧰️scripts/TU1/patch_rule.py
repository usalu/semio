import json,re
W='/Users/ueli/semio-wave-sp/1205/TU1/w/'
A='🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/'
C='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/'
def sub(text,old,new,count=1):
    assert text.count(old)==count,(old[:80],text.count(old))
    return text.replace(old,new)
p=W+A+'🟦️.ts'
t=open(p,encoding='utf8').read()
old=t[t.index('/** 📐️ Resolves a graph-selected compiler unit'):t.index('/** 📏️ Reports every exhausted count')]
new='''/** 🧭️ The authored row of a compiler unit: the row of its own library or binary, and for a test unit the row of the unit it tests (its library of that target, else its binary of that target, else the library of its crate), so a crate's test unit is sized from its library and no row of its own exists. */
function authoredCargoSourceRowV1(rows:readonly (CargoSourceUnitIdentityV1&CargoSourceLimitsV1)[],unit:CargoSourceUnitIdentityV1):(CargoSourceUnitIdentityV1&CargoSourceLimitsV1)|undefined {
 const crate=rows.filter(row=>row.manifest===unit.manifest&&row.packageName===unit.packageName);
 for(const [kind,tested] of unit.kind==="test"?[["library",true],["binary",true],["library",false]] as const:[[unit.kind,true]] as const){
  const found=crate.filter(row=>row.kind===kind&&(!tested||row.target===unit.target));
  if(found.length>1)throw Error("Ambiguous authored Cargo compiler unit Source boundary");
  if(found.length)return found[0];
 }
}
/** 📐️ Resolves a graph-selected compiler unit's authored ceiling before applying a crate's tighter limits. A test unit takes the ceiling of the library or binary it tests. */
export function effectiveCargoSourceBoundaryV1(policy:CargoSourceBoundaryPolicyV1,boundary:CargoCompilationUnitV1["boundary"],unit?:CargoSourceUnitIdentityV1):CargoSourceBoundaryPolicyV1 {
 const limit=(unit&&unit.manifest.split("/").every(part=>part!==""&&part!==".."&&part!==".")&&policy.unitLimits?authoredCargoSourceRowV1(policy.unitLimits,unit):undefined)??policy;
 return {version:1,maxSourceBytes:Math.min(limit.maxSourceBytes,boundary?.maxSourceBytes??Infinity),maxSourceFiles:Math.min(limit.maxSourceFiles,boundary?.maxSourceFiles??Infinity),maxActiveLines:Math.min(limit.maxActiveLines,boundary?.maxActiveLines??Infinity)};
}
'''
t=t.replace(old,new)
open(p,'w',encoding='utf8').write(t)
for p in (W+A+'🧬️schema/🔣️.json',W+C+'🧬️schema/🔣️.json'):
    t=open(p,encoding='utf8').read()
    pat='''"enum": [
              "library",
              "binary",
              "test"
            ]'''
    pat2=re.sub(r'\n( +)"test"\n',r'\n',t) if False else None
    m=re.findall(r'( *)"enum": \[\n *"library",\n *"binary",\n *"test"\n *\]',t)
    assert len(m)==1,(p,m)
    t=re.sub(r'("enum": \[\n *"library",\n *"binary")",?\n *"test"\n( *\])',lambda g:g.group(1)+'"\n'+g.group(2),t) if False else re.sub(r'(\n *"binary"),\n *"test"(\n *\])',r'\1\2',t)
    open(p,'w',encoding='utf8').write(t)
    json.loads(t)
print('ok')
