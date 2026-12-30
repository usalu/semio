import sys,re,os,subprocess,shutil,difflib
n=sys.argv[1]; F="✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🦀️.rs"; S="/private/tmp/claude-501/s/570836594161/scratchpad/m"
t=open(n+"/apply-b.sh",encoding="utf8").read()
shutil.rmtree(S+"/t",ignore_errors=True); os.makedirs(S+"/t/"+os.path.dirname(F)); shutil.copy(F,S+"/t/"+F)
for l in t.split("\n"):
    m=re.match(r"(3d|2d|flow):(\S+?)\??$",l)
    if not m: continue
    d={"3d":n,"2d":n+"/../generation2d-next","flow":n+"/../flow-extensions-next"}[m[1]]; p=d+"/"+m[2]+".patch"
    if not os.path.exists(p) or m[2].startswith("414"): continue
    ls=open(p,encoding="utf8").read().split("\n"); blocks=[];i=0
    while i<len(ls):
        if ls[i].startswith("--- ") and i+1<len(ls) and ls[i+1].startswith("+++ "):
            tgt=ls[i+1][4:].split("\t")[0].strip().strip('"').split("/",1)[-1]; j=i+2
            while j<len(ls) and not (ls[j].startswith("diff ") or (ls[j].startswith("--- ") and j+1<len(ls) and ls[j+1].startswith("+++ "))): j+=1
            if tgt==F: blocks+=ls[i:j]
            i=j
        else: i+=1
    if blocks:
        while blocks and blocks[-1]=="": blocks.pop()
        open(S+"/t/one.patch","w",encoding="utf8").write("\n".join(blocks)+"\n")
        assert subprocess.run(["patch","-p1","-f","-F0","-E","-i","one.patch"],cwd=S+"/t",capture_output=True).returncode==0,m[2]
before=open(S+"/t/"+F,encoding="utf8").read(); lines=before.split("\n")
lost=open(".cache/f/lost/1798018912745-13b6af1cc998/🦀️.rs",encoding="utf8").read().split("\n")
for key in ('action_describe("setShowMode"','action_describe("cycleShowMode"'):
    i=[k for k,l in enumerate(lines) if key in l]; good=[l for l in lost if key in l]; assert len(i)==1==len(good); lines[i[0]]=good[0]
s=[k for k,l in enumerate(lines) if 'ActionArgDef::select("exampleId"' in l]; assert len(s)==1
good=[l for l in lost if 'ActionArgDef::select("exampleId"' in l]; assert len(good)==1
if "examples().iter()" not in lines[s[0]]:
    e=next(k for k in range(s[0],s[0]+16) if lines[k].strip()=="]).required(),"); lines[s[0]:e+1]=good
after="\n".join(lines)
head="Restores three lines another machine (g1-m14, 23 Dec 10:41) wrote over from an older version: the two show-mode descriptions (graph/result are not show modes; law: 👁️show-modes.test.ts) and the example options read from examples().\n\n"
body="".join(difflib.unified_diff([x+"\n" for x in before.split("\n")[:-1]],[x+"\n" for x in after.split("\n")[:-1]],"a/"+F,"b/"+F))
open(n+"/414-show-mode-descriptions.patch","w",encoding="utf8").write(head+body)
p=n+"/apply-b.sh"; t=open(p,encoding="utf8").read()
if "414-" not in t:
    a='"\n# <<< PATCH LIST B'; assert t.count(a)==1; open(p,"w",encoding="utf8").write(t.replace(a,"3d:414-show-mode-descriptions\n"+a))
p=n+"/305-command-arguments.patch"; t=open(p,encoding="utf8").read()
note="Note for g1-m14 (publication notes): this takes `.hidden()` back off the arguments a command requires or a person types; a required argument must be askable, or the palette runs the command empty.\n\n"
if "Note for g1-m14" not in t: open(p,"w",encoding="utf8").write(note+t)
print(body.count("\n-"),body.count("\n+"))
