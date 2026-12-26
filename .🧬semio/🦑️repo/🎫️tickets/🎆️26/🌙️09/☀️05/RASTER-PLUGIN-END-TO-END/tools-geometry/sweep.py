import os,re,sys,json
roots=["🧰️framework","✏️s","🌎️hub"]
skip={"target","node_modules","🧪️tests","tests"}
forced=re.compile(r'maximum_items\s*:\s*(?:1\s*(?:,\s*\.\.\s*[^}]*(?:grant|remaining|available|budget|ceiling|loan|cx\.|owner|outer|parent|caller|limits)|\s*(?=[,}]))|[^,{}]*maximum_items[^,{}]*\.max\(\s*[1-9]|[^,{}]*\.max\(\s*1\s*\))')
plus=re.compile(r'maximum_items\s*=\s*[^;]*\.max\(\s*[1-9]|maximum_items\s*=\s*1\s*;|maximum_items\.max\(\s*[1-9]|maximum_items\.saturating_add|maximum_items\s*\+\s*[1-9]')
guard=re.compile(r'maximum_items\s*(?:==\s*0|<\s*1|<\s*[a-z_]|>\s*0|!=\s*0|>=\s*1)|maximum_items\s*==\s*0|\bitems\s*==\s*0|plugin_grant_funds|retained_work_can_enter|can_enter\(|maximum_items\s*<\s*|funds\(|\.fits\(')
out=[]
for root in roots:
    for d,ds,fs in os.walk(root):
        ds[:]=[x for x in ds if x not in skip]
        for f in fs:
            if not f.endswith(".rs") or f.endswith(("tests.rs","test.rs","_tests.rs","laws.rs")) or "🧪️" in f: continue
            p=os.path.join(d,f); lines=open(p,encoding="utf-8").read().split("\n")
            testfrom=next((i for i,l in enumerate(lines) if re.match(r'\s*#\[cfg\(test\)\]',l) and i+1<len(lines) and re.match(r'\s*(pub )?mod \w+\s*\{',lines[i+1])),len(lines))
            for i,l in enumerate(lines[:testfrom]):
                hits=[m for m in forced.finditer(l)]+[m for m in plus.finditer(l)]
                if not hits: continue
                a=i
                while a>0 and not re.search(r'\bfn\s+[a-z_0-9]+',lines[a]): a-=1
                before="\n".join(lines[a:i])+"\n"+l[:hits[0].start()]
                if re.search(r'#\[(test|semio_test)',"\n".join(lines[max(0,a-3):a+1])): continue
                fn=re.search(r'\bfn\s+([a-z_0-9]+)',lines[a]); fn=fn.group(1) if fn else "?"
                uses_cx="retained_grant()" in "\n".join(lines[a:i+3])
                out.append(dict(p=p,line=i+1,fn=fn,guard=bool(guard.search(before)),cx=uses_cx,text=l[max(0,hits[0].start()-90):hits[0].end()+120]))
json.dump(out,open("/private/tmp/claude-501/s/410251243752/scratchpad/hits.json","w"),ensure_ascii=False)
u=[h for h in out if not h["guard"]]
print(len(out),"hits;",len(u),"without a guard in the function;",sum(h["cx"] for h in u),"of those read cx.retained_grant()")
from collections import Counter
for k,v in Counter(h["p"] for h in u).most_common(): print(v,k[:200])
