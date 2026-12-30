"""🧪 Exercise retry caching across a witnessed authority replacement."""
from hashlib import sha256
from pathlib import Path
import sys

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
source = (generated / "peer-five-bootstrap-candidate.mjs").read_bytes()
assert sha256(source).hexdigest() == "57f95f1a042eba543d3d83fd3dcfb574c285d638aa5b6a4f2a7ec3519fae05b3"
mode = sys.argv[1]
assert mode in ("baseline", "fixed")
candidate = source.decode()

def replace(before, after):
    """🎯 Require one exact scratch anchor."""
    global candidate
    assert candidate.count(before) == 1, before
    candidate = candidate.replace(before, after, 1)

if mode == "fixed":
    replace("const nativeGateMemoryV1=new Map();", "const nativeGateMemoryV1=new Map();\nconst nativeGateFailureMemoryV1=new Map();")
    replace("nativeGateMemoryV1.delete(entry);try{writeAtomic(gateFileV1(entry)", "nativeGateMemoryV1.delete(entry);nativeGateFailureMemoryV1.delete(entry);try{writeAtomic(gateFileV1(entry)")
    replace("if(gate?.ok===false&&gate.sha256===present&&now-gate.atMs<limits.gateRetryMs)return false;", "const rejected=nativeGateFailureMemoryV1.get(entry);\n if(gate?.ok===false&&gate.sha256===present&&rejected?.atMs===gate.atMs&&rejected?.authority===authority&&now-gate.atMs<limits.gateRetryMs)return false;")
    replace('if(!valid){writeGateV1(entry,{ok:false,sha256:present,reason:failure??"native policy attestation mismatch"});return false;}',
            '''if(!valid){
  if(currentExpected!==undefined&&nativeAuthorityTokenV1(entry,present)===authority&&JSON.stringify(currentExpected)===JSON.stringify(expected)&&fileShaV1(file)===present){
   if(writeGateV1(entry,{ok:false,sha256:present,reason:failure??"native policy attestation mismatch"})){
    const rejected=readJson(gateFileV1(entry));
    if(Number.isSafeInteger(rejected?.atMs))nativeGateFailureMemoryV1.set(entry,{authority,atMs:rejected.atMs});
   }
  }
  return false;
 }''')

base = (ticket / "peer-five-stage-test.ts").read_bytes()
assert sha256(base).hexdigest() == "b72aa668c1bd95fd43ebe1a8f17bb7175310380d763e182b4e7aed6d4ec9ed74"
test = base.decode().split("const results=[];", 1)[0].replace('nativeEngineV1,stageNativeV1,testNativeAuthorityV1,testNativeStageFaultV1','nativeEngineV1,gateNativeV1,testNativeAuthorityV1')
test = test.replace('/peer-five-bootstrap-candidate.mjs', f'/peer-five-cache-{mode}.mjs').replace('"./🗑️generated/', '"./')
for name in ("recovery-checkpoint.ts","accepted-reference-store.ts","acceptance-witness.ts","peer-native-owner-wire-1333.ts","peer-five-stage-authority.ts","peer-five-stage.cases.json","peer-five-stage.schema.json"):
    test = test.replace(f'./{name}', f'../{name}')
test = test.replace('peer-five-stage.cases.json','peer-five-cache.cases.json').replace('peer-five-stage.schema.json','peer-five-cache.schema.json')
test = test.replace('resolve(import.meta.dir,"🗑️generated")','resolve(import.meta.dir)').replace('join(base,"peer-five-stage-")','join(base,"peer-five-cache-")')
needle = r'#!/bin/sh\nprintf "%s\\n" "$SELF_REPORT"\n'
assert test.count(needle) == 1
test = test.replace(needle,r'#!/bin/sh\nprintf x >> "$TRACE"\nprintf "%s\\n" "$SELF_REPORT"\n')
test += (ticket / "peer-five-cache-tail.ts.txt").read_text().replace("MODE", f'"{mode}"')
for path, value in ((generated/f"peer-five-cache-{mode}.mjs",candidate),(generated/f"peer-five-cache-{mode}.ts",test)):
    if path.exists():
        assert path.read_text() == value
    else:
        path.write_text(value)
    print(path.name,sha256(value.encode()).hexdigest())
