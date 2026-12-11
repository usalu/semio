from pathlib import Path
import copy,json,runpy
w=runpy.run_path(str(Path(__file__).with_name("en1997-interface-recovery-oracle.py")));engine=w["engine"]
b=Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🖼️set-product-type5-evidence/✅apply")
read=lambda n:json.loads((b/("🔣️."+n+".json")).read_text())
before=read("before");after=read("after");args=read("mutation")["SetProductType5Evidence"];kind="set-product-type5-evidence"
actual=engine.apply_mutation(before,kind,args);assert actual==after
for name,payload in engine.inverse_mutation([kind],before,kind,args):actual=engine.apply_mutation(actual,name,payload)
assert actual==before
variant=copy.deepcopy(before);variant["catalogue"]["products"][0]["variants"]=[{"id":"v1","type5":None},{"id":"v2","type5":None}];args={**args,"variantId":"v2"};changed=engine.apply_mutation(variant,kind,args)
assert changed["catalogue"]["products"][0]["type5"] is None
assert changed["catalogue"]["products"][0]["variants"][0]["type5"] is None
assert changed["catalogue"]["products"][0]["variants"][1]["type5"]==args["newEvidence"]
for name,payload in engine.inverse_mutation([kind],variant,kind,args):changed=engine.apply_mutation(changed,name,payload)
assert changed==variant
try:engine.apply_mutation(variant,kind,{**args,"variantId":"missing"})
except engine.Refused as error:assert error.code=="mutation.target-missing"
else:raise AssertionError("missing variant was accepted")
try:engine.apply_mutation(before,kind,{**args,"variantId":None,"newEvidence":{"geometryId":"missing","recognition":None}})
except engine.Refused as error:assert error.code=="mutation.invalid-reference"
else:raise AssertionError("missing geometry was accepted")
for timestamp in ("2025-02-29T00:00:00Z", "2024-01-01T24:00:00Z"):
 test=copy.deepcopy(before);test["catalogue"]["productClasses"]=[{"id":"class"}];evidence={"geometryId":"geom.filter","recognition":{"assessedClassId":"class","assessedGeometryFingerprint":"hash","assessor":"reviewer","assessedAt":timestamp}}
 try:engine.apply_mutation(test,kind,{**args,"variantId":None,"newEvidence":evidence})
 except engine.Refused as error:assert error.code=="mutation.invalid-evidence"
 else:raise AssertionError("invalid timestamp was accepted")
print("Type 5 generic oracle product and variant set, sibling isolation, inverse and missing-variant refusal passed")
