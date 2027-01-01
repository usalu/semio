#!/usr/bin/env python3
"""🧵️ join-second-build.py <number>: joins the stages of the second build, in order, over the text of the first build into second-build-check-<number>-folder and second-build-joined-<number>-stage. Stops at the first conflict; nothing is guessed. TOP: stages written over the joined text itself, laid on it only where their base is exactly that text; two of them on one file are joined. --look writes nothing."""
import hashlib,json,os,shutil,subprocess,sys
H=os.path.expanduser("~/.local/share/semio/");B=H+"speed-keys-2-new-folder/";W="/private/tmp/claude-501/s/721204036117/scratchpad/j/";N=sys.argv[1]
ST=["sync-keeps-waiting-files-2-stage","second-build-own-lines-stage","second-build-save-stage","second-build-old-deletions-stage","second-build-heads-stage","second-build-lean-memory-stage"];TOP=["second-build-receiving-turn-stage","second-build-looks-before-sending-stage"];T={};bad=0;h=lambda b:hashlib.sha256(b).hexdigest();rd=lambda p:open(p,"rb").read()
for s in ST:
    d=json.load(open(H+s+"/stage.json",encoding="utf8"));assert not d.get("deletes"),s
    for p,base in d["bases"].items():
        n=rd(H+s+"/tree/"+p);b=rd(B+p) if os.path.isfile(B+p) else None
        if (h(b) if b is not None else None)!=base:print("BASE DIFFERS",s,p[-70:]);bad+=1
        if p not in T:T[p]=n;continue
        shutil.rmtree(W,ignore_errors=True);os.makedirs(W)
        for k,v in(("a",T[p]),("b",b or b""),("c",n)):open(W+k,"wb").write(v)
        r=subprocess.run(["git","merge-file","-p","a","b","c"],cwd=W,capture_output=True);print("joined  " if r.returncode==0 else "CONFLICT",s,p[-60:]);bad+=r.returncode!=0;T[p]=r.stdout
J=dict(T)
for s in TOP:
    d=json.load(open(H+s+"/stage.json",encoding="utf8"));assert not d.get("deletes"),s
    for p,base in d["bases"].items():
        b=J.get(p,rd(B+p) if os.path.isfile(B+p) else None);n=rd(H+s+"/tree/"+p)
        if (h(b) if b is not None else None)!=base:print("BASE DIFFERS FROM THE JOINED TEXT",s,p[-70:]);bad+=1;continue
        if T.get(p,b)==b:T[p]=n;print("on top  ",s,p[-60:]);continue
        shutil.rmtree(W,ignore_errors=True);os.makedirs(W)
        for k,v in(("a",T[p]),("b",b or b""),("c",n)):open(W+k,"wb").write(v)
        r=subprocess.run(["git","merge-file","-p","a","b","c"],cwd=W,capture_output=True);print("joined on top" if r.returncode==0 else "CONFLICT",s,p[-60:]);bad+=r.returncode!=0;T[p]=r.stdout
if "--look" in sys.argv:print("only looked;",bad,"in the way");sys.exit(bool(bad))
if bad:sys.exit(1)
S,D=H+f"second-build-joined-{N}-stage/",H+f"second-build-check-{N}-folder/";assert not os.path.exists(D) and not os.path.exists(S);subprocess.run(["cp","-Rc",B,D],check=True)
for p,v in T.items():
    for q in(S+"tree/"+p,D+p):
        os.makedirs(os.path.dirname(q),exist_ok=True)
        if os.path.exists(q):os.chmod(q,0o644)
        open(q,"wb").write(v)
json.dump({"version":1,"id":f"second-build-joined-{N}","lane":"agent","title":"CHECK ONLY: the second sync program over the text of the first build: "+", ".join(ST+TOP),"after":[],"bases":{p:h(rd(B+p)) if os.path.isfile(B+p) else None for p in T},"deletes":[]},open(S+"stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1);print(len(T),"files joined into",D)
W2=H+"second-build-work-folder/";os.makedirs(W2,exist_ok=True);subprocess.run(["rsync","-rlc","--delete",D,W2],check=True);print("work folder is check-"+N)
