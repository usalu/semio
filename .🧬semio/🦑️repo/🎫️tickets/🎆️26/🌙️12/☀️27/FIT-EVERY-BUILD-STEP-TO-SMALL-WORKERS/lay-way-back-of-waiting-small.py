"""↩️ Lays the way back of the two "waiting small" stages, ready before they land: `waiting-small-way-back-1-stage` gives every changed file the text it had before, `waiting-small-way-back-2-stage` takes the new files away. In this order, so that no text names a file that is gone. The texts before come from the bases kept in the stages, never from live. usage, from the checkout root: python3 -I lay-way-back-of-waiting-small.py"""
import hashlib,json,os,shutil
H=os.path.expanduser("~/.local/share/semio/");A,B="a-restart-is-supervised-through-the-door-role-stage","a-waiting-command-waits-outside-and-asks-the-warden-stage"
a,b=(json.load(open(H+n+"/stage.json"))["bases"] for n in(A,B));sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest()
final={p:H+(B if p in b else A)+"/tree/"+p for p in {**a,**b}};before={p:a[p] if p in a else b[p] for p in final};kept=lambda h:next(H+n+"/base/"+h for n in(A,B) if os.path.exists(H+n+"/base/"+h))
def lay(name,title,texts,gone):
    S=H+name;shutil.rmtree(S,ignore_errors=True);os.makedirs(S+"/base");os.makedirs(S+"/tree")
    for p in [*texts,*gone]:shutil.copyfile(final[p],S+"/base/"+sha(final[p]))
    for p in texts:
        os.makedirs(os.path.dirname(S+"/tree/"+p),exist_ok=True);shutil.copyfile(kept(before[p]),S+"/tree/"+p);assert sha(S+"/tree/"+p)==before[p]
    json.dump({"version":1,"id":name,"lane":"agent","title":title,"bases":{p:sha(final[p]) for p in [*texts,*gone]},"deletes":gone},open(S+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1);print(name,len(texts),"texts back,",len(gone),"files away")
lay("waiting-small-2-way-back-1-stage","way back 1 of 2: the texts from before waiting small",[p for p in final if before[p] is not None],[])
lay("waiting-small-2-way-back-2-stage","way back 2 of 2: the files of waiting small are taken away",[],[p for p in final if before[p] is None])
