import json,re,sys
A="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/"
L=open(sys.argv[1],encoding="utf-8").read().split("\n")
before=json.loads("\n".join(L))
def idx(prefix,start=0):
    return next(i for i in range(start,len(L)) if L[i].startswith(prefix))
def dedent(rows,n=2):
    return [r[n:] if r.startswith(" "*n) else r for r in rows]
ceil_start=idx('        "unitCeiling": {');verdict=idx('    "UnitCeilingVerdictV1": {');messages=idx('    "Messages": {')
ceil_end=verdict-3
assert L[ceil_end]=="        }" and L[verdict-2]=="      }" and L[verdict-1]=="    },"
post_start=idx('        "postLink": {');post_end=idx('        },',post_start)
obs=idx('    "ObservationV1": {');obs_end=idx('    "MemoryCapacityV1": {')
keys=["headroom","quantile","window","storeDirectory","storeFile","unitHistoryReadMaximumBytes","unitHistoryReadMaximumLineBytes","unitHistoryGrowthFactor","forecastSizeToleranceBasisPoints"]
rows={k:idx(f'        "{k}": ') for k in keys}
for k,i in rows.items(): assert L[i].endswith(","),k
def head(id_,title):
    return ['{','  "$schema": "http://json-schema.org/draft-07/schema#",',f'  "$id": "schema://repo.build/{id_}",',f'  "title": "{title}",','  "definitions": {']
ceiling=head("UnitCeilingV1","Compile-memory ceiling: the budget per worker class, the closed carving lists and the verdict applied to recorded observations")+['    "UnitCeilingPolicyV1": {','      "const": {']+dedent(L[ceil_start+1:ceil_end])+['      }','    },']+L[verdict:messages]+['  }','}','']
ceil_text="\n".join(ceiling)
post=head("PostLinkV1","Post-link tools admitted like compile units")+['    "PostLinkPolicyV1": {','      "const": {']+dedent(L[post_start+1:post_end])+['      }','    }','  }','}','']
peak=head("LearnedPeaksV1","Learned peaks: the unit ledger, its rows and the prediction drawn from them")+['    "LearnedPeaksPolicyV1": {','      "const": {']+[L[rows[k]] for k in keys]+['      }','    },']+L[obs:obs_end]+['  }','}','']
peak[peak.index('      }')-1]=peak[peak.index('      }')-1].rstrip(",")
remove=set(range(ceil_start,ceil_end+1))|set(range(verdict,messages))|set(range(post_start,post_end+1))|set(range(obs,obs_end))|set(rows.values())
main=[l for i,l in enumerate(L) if i not in remove]
def fix(rows_):
    out="\n".join(rows_)
    out=re.sub(r',(\s*\n\s*[}\]])',r'\1',out)
    return out
main_text=fix(main).replace("Memory-aware rustc admission: policy, wrapper wire protocol and recorded unit observations","Memory-aware rustc admission: policy and wrapper wire protocol")
files={"🏔️ceiling":fix(ceiling),"🛠️post-link":fix(post),"📒️learned-peaks":fix(peak)}
mainj=json.loads(main_text)
cj=json.loads(files["🏔️ceiling"]);pj=json.loads(files["🛠️post-link"]);lj=json.loads(files["📒️learned-peaks"])
P=before["definitions"]["Policy"]["const"]
assert cj["definitions"]["UnitCeilingPolicyV1"]["const"]==P["unitCeiling"]
assert cj["definitions"]["UnitCeilingVerdictV1"]==before["definitions"]["UnitCeilingVerdictV1"]
assert pj["definitions"]["PostLinkPolicyV1"]["const"]==P["postLink"]
assert lj["definitions"]["ObservationV1"]==before["definitions"]["ObservationV1"]
assert lj["definitions"]["LearnedPeaksPolicyV1"]["const"]=={k:P[k] for k in keys}
rest={k:v for k,v in P.items() if k not in keys+["unitCeiling","postLink"]}
assert mainj["definitions"]["Policy"]["const"]==rest
for n in before["definitions"]:
    if n not in ("Policy","UnitCeilingVerdictV1","ObservationV1"): assert mainj["definitions"][n]==before["definitions"][n],n
if "--write" in sys.argv:
    open(A+"🧬️schema/🔣️.json","w",encoding="utf-8").write(main_text)
    import os
    for d,t in files.items():
        os.makedirs(A+d+"/🧬️schema",exist_ok=True)
        open(A+d+"/🧬️schema/🔣️.json","w",encoding="utf-8").write(t)
print({d:len(t) for d,t in files.items()},len(main_text))
