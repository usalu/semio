import json,sys
C="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚖️clash/"
fp=C+"🧪️tests/🧫️fixtures/🔣️.json";sp=C+"🧬️schema/🔣️.json"
A,B,Cc,Z="aaaa1111","bbbb2222","cccc3333","ffff9999"
def h(n):return "%d-000000-a"%(1700000000000+n)
def ev(n,op,sha,base,reassert=False):
    row={"hlc":h(n),"operation":op,"sha256":sha,"base":base}
    if reassert:row["reassert"]=True
    return row
def vec(name,events,verdicts,head,chain):
    return {"name":name,"events":events,"verdicts":[{"hlc":e["hlc"],"verdict":v} for e,v in zip(events,verdicts)],"head":head,"chain":chain}
P,D="put","delete"
seq=["0000%04x"%i for i in range(1,19)]
long=[ev(i+1,P,seq[i],seq[i-1] if i else None) for i in range(18)]+[ev(19,P,"beef0001",seq[0]),ev(20,P,"beef0002",seq[2])]
V=[
vec("create on an absent path",[ev(1,P,A,None)],["admitted"],A,[A]),
vec("a straight line of edits is admitted",[ev(1,P,A,None),ev(2,P,B,A),ev(3,P,Cc,B)],["admitted"]*3,Cc,[Cc,B,A]),
vec("two concurrent edits on one base: the later hlc is refused as stale",[ev(1,P,A,None),ev(2,P,B,A),ev(3,P,Cc,A)],["admitted","admitted","stale-base"],B,[B,A]),
vec("old bytes re-put with a fresh hlc and an empty register",[ev(1,P,A,None),ev(2,P,B,A),ev(3,P,A,None)],["admitted","admitted","no-base"],B,[B,A]),
vec("old bytes re-put on the base they were read from",[ev(1,P,A,None),ev(2,P,B,A),ev(3,P,A,A)],["admitted","admitted","stale-base"],B,[B,A]),
vec("the content of the head is a no-op whatever its base",[ev(1,P,A,None),ev(2,P,B,A),ev(3,P,B,Z)],["admitted","admitted","noop"],B,[B,A]),
vec("a delete on the head",[ev(1,P,A,None),ev(2,D,None,A)],["admitted","admitted"],None,[A]),
vec("a create after a delete",[ev(1,P,A,None),ev(2,D,None,A),ev(3,P,B,None)],["admitted","admitted","admitted"],B,[B,A]),
vec("a put written on content that was deleted since is refused",[ev(1,P,A,None),ev(2,D,None,A),ev(3,P,B,A)],["admitted","admitted","stale-base"],None,[A]),
vec("a delete on a stale base",[ev(1,P,A,None),ev(2,P,B,A),ev(3,D,None,A)],["admitted","admitted","stale-base"],B,[B,A]),
vec("a delete of an absent path",[ev(1,D,None,None)],["noop"],None,[]),
vec("a reassert without the head as base over live content",[ev(1,P,A,None),ev(2,P,B,A),ev(3,P,A,None,True)],["admitted","admitted","no-base"],B,[B,A]),
vec("a reassert on the head restores old bytes",[ev(1,P,A,None),ev(2,P,B,A),ev(3,P,A,B,True)],["admitted","admitted","admitted"],A,[A,B]),
vec("a base that was never in the chain",[ev(1,P,A,None),ev(2,P,B,A),ev(3,P,Cc,Z)],["admitted","admitted","foreign-base"],B,[B,A]),
vec("the chain keeps the last 16 contents: an evicted base is foreign, a kept one stale",long,["admitted"]*18+["foreign-base","stale-base"],seq[17],seq[::-1][:16]),
]
f=json.load(open(fp,encoding="utf8"))
if "admission" not in f:
    f["admission"]=V;open(fp,"w",encoding="utf8").write(json.dumps(f,ensure_ascii=False,indent=1)+"\n")
s=json.load(open(sp,encoding="utf8"));d=s["definitions"]
if "AdmissionVector" not in d:
    d["AdmissionEvent"]={"description":"EN: one content event of one path as the admission rule sees it: put or delete, the content it leaves (null for a delete), the content its author read (base, null for a create) and the explicit republish marker. DE: ein Inhaltsereignis eines Pfads, wie die Zulassungsregel es sieht.","type":"object","additionalProperties":False,"required":["hlc","operation","sha256","base"],"properties":{"hlc":{"$ref":"#/definitions/Hlc"},"operation":{"enum":["put","delete"]},"sha256":{"$ref":"#/definitions/Sha"},"base":{"$ref":"#/definitions/Sha"},"reassert":{"const":True}}}
    d["AdmissionVerdict"]={"description":"EN: admitted = the base is the head and the content changes the head; noop = the event leaves the content the head already has (or deletes an absent path); stale-base = written on an older admitted content; foreign-base = written on content that is not among the last 16; no-base = no base over live content. DE: zugelassen, ohne Wirkung, veraltete Basis, fremde Basis, keine Basis.","enum":["admitted","noop","stale-base","foreign-base","no-base"]}
    d["AdmissionVector"]={"type":"object","additionalProperties":False,"required":["name","events","verdicts","head","chain"],"properties":{"name":{"type":"string","minLength":1},"events":{"type":"array","minItems":1,"items":{"$ref":"#/definitions/AdmissionEvent"}},"verdicts":{"type":"array","items":{"type":"object","additionalProperties":False,"required":["hlc","verdict"],"properties":{"hlc":{"$ref":"#/definitions/Hlc"},"verdict":{"$ref":"#/definitions/AdmissionVerdict"}}}},"head":{"$ref":"#/definitions/Sha"},"chain":{"type":"array","maxItems":16,"items":{"type":"string","pattern":"^[0-9a-f]{8,64}$"}}}}
    d["Fixture"]["required"]=["version","vectors","stale","admission"]
    d["Fixture"]["properties"]["admission"]={"type":"array","minItems":1,"items":{"$ref":"#/definitions/AdmissionVector"}}
    open(sp,"w",encoding="utf8").write(json.dumps(s,ensure_ascii=False,indent=2)+"\n")
print("ok")
