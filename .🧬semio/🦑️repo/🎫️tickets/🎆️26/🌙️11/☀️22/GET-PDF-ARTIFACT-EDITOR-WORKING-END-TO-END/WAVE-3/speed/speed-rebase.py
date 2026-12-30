import os,re,subprocess
S="/private/tmp/claude-501/s/220557786835/scratchpad"; L="/Users/ueli/Documents/semio"
T=L+"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/WAVE-3/speed"
C="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🟦️.tsx"
W="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🪟️windows/🦀️.rs"
def edit(rel,pairs):
    p=S+"/speed-rb/new/"+rel; s=open(p).read()
    for old,new in pairs:
        assert s.count(old)==1,(rel,old[:70],s.count(old)); s=s.replace(old,new)
    open(p,"w").write(s)
def rejected(rel):
    for hunk in re.split(r'^@@.*\n',open(S+"/speed-rb/new/"+rel+".rej").read(),flags=re.M)[1:]:
        lines=hunk.splitlines(True); run=[]; old=[]; new=[]
        for l in lines+[" "]:
            if l[:1]=="-": old.append(l[1:])
            elif l[:1]=="+": new.append(l[1:])
            else:
                if old or new: run.append(("".join(old),"".join(new))); old=[]; new=[]
        edit(rel,run)
rejected(C); rejected(W)
for name in ["1-canvas-host.patch","3-paged-canvas-clone.patch"]:
    text=open(T+"/"+name,encoding="utf8").read()
    pairs=re.findall(r'^--- (\S.*?)\n\+\+\+ b/(.*?)\n',text,flags=re.M)
    out=b""
    for old,rel in pairs:
        added=old=="/dev/null"
        a="/dev/null" if added else S+"/speed-rb/base/"+rel
        r=subprocess.run(["diff","-u","--label","/dev/null" if added else "a/"+rel,"--label","b/"+rel,a,S+"/speed-rb/new/"+rel],capture_output=True)
        assert r.returncode==1,(rel,r.returncode,r.stderr); out+=r.stdout
    open(T+"/"+name,"wb").write(out); print(name,len(out),len(pairs))
