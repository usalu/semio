import os,re
R=os.environ["R"]
p=R+"/🟦️.ts"
s=open(p).read()
def sub(a,b,count=1):
    global s
    assert s.count(a)==count,(s.count(a),a[:70])
    s=s.replace(a,b)
sub(" if(!rebasing&&await fleetReadsReassertV1(storeRoot,originId))sweepHeldV1(replica);\n","")
sub(',marks=kinds&&(reassertions.get(replica)?.size??0)>0&&await fleetReadsReassertV1(storeRoot,originId);',';')
sub('current.unverified===true&&!(marks&&reassertions.get(replica)?.has(entry.path)===true),base=','current.unverified===true,base=')
sub('...((marks&&reassertions.get(replica)?.delete(entry.path)===true)||restoresDeletedV1(replica,entry.path,current,item.sha256!,kinds)?{reassert:true as const}:{})','...(restoresDeletedV1(replica,entry.path,current,item.sha256!,kinds)?{reassert:true as const}:{})')
sub("  audit(event,head);\n  reassertHead(replica,origin,event,head);\n","  audit(event,head);\n")
a=s.index("const reasserted=new WeakMap")
m=re.compile(r"\nfunction reassertHead\(.*?\n}\n",re.S).search(s,a)
s=s[:a]+s[m.end():].lstrip("\n")
a=s.index("/** 🧾️ The one rule for a held put"); b=s.index("function auditHeld(")
s=s[:a]+s[b:]
sub("type HeldLedgerV1={fast:Map<string,Set<string>>;fastOffset:number;sweep:Array<readonly [string,string,string|null]>;at:number;offset:number|undefined;target:number};","type HeldLedgerV1={fast:Map<string,Set<string>>;fastOffset:number};")
sub("state={fast:new Map(),fastOffset:0,sweep:[],at:0,offset:undefined,target:0};","state={fast:new Map(),fastOffset:0};")
a=s.index("  const pending=priors.get(replica)?.get(id);"); b=s.index("  const stale=event.operation===\"put\"&&!adopting")
s=s[:a]+s[b:]
sub("  if(plain||event.operation===\"delete\")reassertHeldV1(replica,origin,event);\n","")
sub("reason});reassertHeldV1(replica,origin,event);}","reason});}")
sub("import {fleetReadsKindV1,fleetReadsReassertCachedV1,fleetReadsReassertV1,fleetReadsSetsV1}","import {fleetReadsKindV1,fleetReadsSetsV1}")
open(p,"w").write(s)
