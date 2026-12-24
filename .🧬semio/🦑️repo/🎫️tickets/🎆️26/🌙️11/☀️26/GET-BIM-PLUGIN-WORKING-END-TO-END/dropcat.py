"""usage: dropcat.py ROOT; drops the generated IFC catalog component crates from the lock files whose workspaces do not list them, and their dependency lines everywhere"""
import re,os,sys
R=sys.argv[1].rstrip("/")+"/"; N=r'semio-s-artifact-stdio-ifc(?:2x3|4|4x3-add2)-catalog-(?:entities|types|functions|rules)-\d+'
for l,member in (("🌎️hub/Cargo.lock",0),("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock",0),("✏️s/Cargo.lock",0),("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/Cargo.lock",0),("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/Cargo.lock",1)):
    f=R+l; s=open(f,encoding="utf-8").read(); p=re.split(r'(?m)^(?=\[\[package\]\])',s); a=len(p)
    if not member: p=[x for x in p if not re.search(rf'^name = "{N}"$',x,re.M)]
    n="".join(p); n,k=re.subn(rf'(?m)^ "{N}",\n','',n); n=n.rstrip("\n")+"\n"
    t=f+".tmp"; open(t,"w",encoding="utf-8").write(n); os.chmod(t,os.stat(f).st_mode); os.replace(t,f); print(l[-40:],"packages dropped",a-len(p),"dependency lines",k)
