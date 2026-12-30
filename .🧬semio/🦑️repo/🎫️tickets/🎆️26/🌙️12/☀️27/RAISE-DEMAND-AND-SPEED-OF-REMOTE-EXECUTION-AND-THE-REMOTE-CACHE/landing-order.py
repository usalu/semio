# -*- coding: utf-8 -*-
"""🧾️ Checks a landing order: which files are in more than one stage, whether each later stage is built on the text the earlier ones leave, unlisted and missing files, and what the cache reloads. Read only. Usage, from the checkout root: python3 landing-order.py <stage without -stage>... ; exit 1 when a stage does not follow."""
import hashlib,json,os,sys
S=os.path.expanduser("~/.local/share/semio/");C=json.load(open(".cache/f/sidecars/cache.runtime-closure.json"));C={k.replace(os.getcwd()+"/","") for k in C}
h=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.exists(p) else None
now,owner,wrong,files={},{},0,set()
for n in sys.argv[1:]:
    s=S+n+"-stage/";m=json.load(open(s+"stage.json",encoding="utf8"));b=m["bases"];tree={os.path.relpath(os.path.join(r,f),s+"tree") for r,_,fs in os.walk(s+"tree") for f in fs}
    live=sum(h(k)==h(s+"tree/"+k) for k in b);bad=[];both=[]
    for k,v in b.items():
        have=now[k] if k in now else h(k)
        if k in owner:both.append((k,owner[k]))
        if have!=v:bad.append(k)
    print(f"{n}: {len(b)} files, {sum(k in C for k in b)} loaded by the cache"+(f", {live} already live" if live else "")+(f", UNLISTED {len(tree-set(b))}" if tree-set(b) else "")+(f", after {m.get('after')}" if m.get("after") else ""))
    for k,o in both:print("   shared with",", ".join(o),"|",k.split("🏗️build/",1)[-1][-80:],"| follows" if k not in bad else "| DOES NOT FOLLOW")
    for k in bad:
        if k not in dict(both):print("   DOES NOT FOLLOW live |",k.split("🏗️build/",1)[-1][-80:])
    wrong+=len(bad);files|=set(b)
    for k in b:now[k]=h(s+"tree/"+k);owner.setdefault(k,[]).append(n)
print(len(files),"files in all;","every stage follows" if not wrong else f"{wrong} file(s) do not follow");sys.exit(1 if wrong else 0)
