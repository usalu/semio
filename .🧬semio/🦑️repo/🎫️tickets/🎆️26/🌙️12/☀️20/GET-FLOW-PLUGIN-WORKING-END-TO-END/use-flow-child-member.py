"""👥️ Makes Flow use only its own child kind: use-flow-child-member.py <repository root>/ [--write]"""
import os,re,sys
W="--write" in sys.argv
FM="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🌊️flow/👥️member/📦️packages/🦀️rust"
for root in ([x for x in sys.argv[1:] if x.startswith("/")] or ("/private/tmp/claude-501/flowapp/","/Users/ueli/Documents/semio/")):
    assert os.path.exists(root+FM+"/Cargo.toml")
    n=0
    for base in ("✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow","🌎️hub/🧩️compositions/🌊️flow"):
        for r,d,f in os.walk(root+base):
            d[:]=[x for x in d if x not in("node_modules","target",".cache")]
            for x in f:
                p=r+"/"+x
                if x.endswith(".rs"):
                    t=open(p).read();u=t.replace("semio_s_artifact_stdio_semio::SemioMembers","semio_s_artifact_stdio_semio_flow_member::SemioFlowMember")
                    u=re.sub(r"\bSemioMembers\b","SemioFlowMember",u)
                    if u!=t:n+=1;W and open(p,"w").write(u)
                elif x=="Cargo.toml":
                    t=open(p).read()
                    if "semio-s-artifact-stdio-semio = {" in t and p!=root+base+"/Cargo.toml":
                        m=re.search(r'\[lib\][^\[]*?path = "(.*?)"',t,re.S);lib=os.path.normpath(r+"/"+(m.group(1) if m else "src/lib.rs"))
                        pk=re.search(r'name = "(.*?)"',t).group(1)
                        uses=pk in("semio-hub-flow","semio-hub-flow-editor-app","semio-hub-flow-viewer-app") or any(k in pk for k in("editor","viewer","tests")) or pk=="semio-s-artifact-flow-flow"
                        line='semio-s-artifact-stdio-semio = { workspace = true }\n'
                        have="semio-s-artifact-stdio-semio-flow-member" in t
                        u=t.replace(line,'semio-s-artifact-stdio-semio-flow-member = { workspace = true }\n' if uses and not have else "")
                        print(("use " if uses else "drop"),pk,u!=t)
                        W and open(p,"w").write(u)
    p=root+"✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.toml";t=open(p).read()
    i=t.index("[workspace.dependencies.semio-s-artifact-stdio-semio]");print(t[i:i+200])
    e=t.index("\n[",i+5)
    if "[workspace.dependencies.semio-s-artifact-stdio-semio-flow-member]" not in t:
        u=t[:i]+'[workspace.dependencies.semio-s-artifact-stdio-semio-flow-member]\npath = "../../../🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🌊️flow/👥️member/📦️packages/🦀️rust"\n'+t[e:];W and open(p,"w").write(u)
    p=root+"🌎️hub/Cargo.toml";t=open(p).read();print("hub has flow-member:","semio-s-artifact-stdio-semio-flow-member" in t)
    if "semio-s-artifact-stdio-semio-flow-member" not in t:
        k='semio-s-artifact-stdio-semio = { path = "../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/📦️packages/🦀️rust" }\n';assert k in t
        W and open(p,"w").write(t.replace(k,k+f'semio-s-artifact-stdio-semio-flow-member = {{ path = "../{FM}" }}\n'))
    print(root,"rs changed",n)
