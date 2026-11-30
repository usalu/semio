"""H313: restages H288 stage-1 onto live: the four test-file files whose live version gained the capacity port, the verdict-channel scrub and their tests are merged by hand-picked live-only hunks (the bases are no longer recoverable). usage: restage288.py <stage> <out>"""
import difflib,hashlib,json,os,shutil,sys
R="/Users/ueli/Documents/semio";stage,out=sys.argv[1:3]
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/"
shutil.rmtree(out,ignore_errors=True);shutil.copytree(stage,out)
sha=lambda b:hashlib.sha256(b).hexdigest()
markers={
 "⌨️command/🟦️.ts":["createTestFileCapacityV1"],
 "🔣️.json":["SEMIO_TEST_FILE_RESULT"],
 "🧪️tests/🟦️.ts":["policy.result.variable","what only the runner needs","a local run holds a capacity grant","a suite books the peak"],
 "🏃️run/🟦️.ts":["TestFileCapacityV1","ports.capacity","Object.assign(environment,grant.environment)"],
}
d=json.load(open(out+"/stage.json",encoding="utf8"))
for name,keys in markers.items():
    p=B+name;live=open(R+"/"+p,encoding="utf8").read().split("\n");mine=open(out+"/tree/"+p,encoding="utf8").read().split("\n")
    sm=difflib.SequenceMatcher(None,live,mine,autojunk=False);res=[]
    for tag,i1,i2,j1,j2 in sm.get_opcodes():
        if tag=="equal":res+=live[i1:i2];continue
        liveside="\n".join(live[i1:i2])
        if tag in("delete","replace") and any(k in liveside for k in keys):res+=live[i1:i2]
        else:res+=mine[j1:j2]
    text="\n".join(res)
    if name=="🏃️run/🟦️.ts":
        lines=text.split("\n")
        k=next(k for k,l in enumerate(lines) if l.startswith("   }catch(error){if(cancelled"))
        lines.insert(k,"    });")
        text="\n".join(lines)
    open(out+"/tree/"+p,"w",encoding="utf8").write(text)
    d["bases"][p]=sha(open(R+"/"+p,"rb").read())
    os.makedirs(out+"/base",exist_ok=True);shutil.copy(R+"/"+p,out+"/base/"+d["bases"][p])
json.dump(d,open(out+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1)
