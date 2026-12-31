#!/usr/bin/env python3
"""🏷️ exports-changed.py <stage>...: which exported types a stage changes; only then can a file further away than the direct importers get a type error. Compares, for every changed TypeScript program file, the head of each exported declaration (a type or interface whole, a function up to its body, a constant up to its value or its arrow) between live and the stage, comments left out. A constant or function without a written result type is INFERRED: its type may change with its body, so it is named when its body changed. A new file has no importer yet. JSON files are named, because TypeScript reads their shape. Exit 0: no exported type changes."""
import json,os,re,sys
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");HEAD=re.compile(r"^export\s+(?:declare\s+)?(?:abstract\s+)?(?:async\s+)?(type|interface|enum|class|function\*?|const|let)\s+([\w$]+)",re.M);worst=0
def items(t):
    t=re.sub(r"/\*.*?\*/","",t,flags=re.S);t=re.sub(r"^\s*//.*$","",t,flags=re.M);at=[(m.start(),m[1],m[2]) for m in HEAD.finditer(t)];out={}
    for i,(a,kind,name) in enumerate(at):
        body=t[a:at[i+1][0] if i+1<len(at) else len(t)];e=re.search(r"\n(?=(?:const|let|function|type|interface|async|class|import|if|for|try)\b)",body);body=(body[:e.start()] if e else body).strip()
        if kind in("type","interface","enum","class"):head,open_=body,False
        else:
            depth=0;end=len(body)
            for j,c in enumerate(body):
                if c in "([":depth+=1
                elif c in ")]":depth-=1
                elif depth==0 and (c=="{" and kind.startswith("function") and re.search(r"[)\w>\]]\s*$",body[:j]) and not re.search(r":\s*$",body[:j]) or body.startswith("=>",j) or c=="=" and kind in("const","let") and not re.match(r"=\s*(?:async\s*)?(?:<[^>]*>)?\(",body[j:]) and not body.startswith("=>",j)):end=j;break
            head=body[:end];open_=not re.search(r"\)\s*:\s*\S",head) if "(" in head else ":" not in head
        out[name]=(" ".join(head.split()),open_,body)
    out["* "]=(" ".join(sorted(re.findall(r"^export\s*(?:type\s*)?(?:\*|\{[^}]*\}).*$",t,re.M))),False,"");return out
for s in sys.argv[1:]:
    b=json.load(open(S+s+"/stage.json"))["bases"];said=[]
    for p,v in b.items():
        if v is None or "🧪️tests/" in p or ".test." in p:continue
        if p.endswith(".json"):said.append(("JSON, shape read by its importers",p,""));continue
        if not re.search(r"\.[cm]?tsx?$",p):continue
        a,c=items(open(L+p,encoding="utf8").read()),items(open(S+s+"/tree/"+p,encoding="utf8").read())
        for n in sorted(set(a)|set(c)):
            x,y=a.get(n),c.get(n)
            if x is None:said.append(("new name",p,n))
            elif y is None:said.append(("NAME GONE",p,n))
            elif x[0]!=y[0]:said.append(("CHANGED",p,n+": "+x[0][:150]+"  ->  "+y[0][:150]))
            elif y[1] and x[2]!=y[2]:said.append(("INFERRED, body changed",p,n))
    hard=[r for r in said if r[0]!="new name"];worst|=bool(hard);print("==",s,"no exported type changes" if not hard else f"{len(hard)} to look at",f"({len(said)-len(hard)} new names)");[print("  ",k,"|",p[-60:],"|",n) for k,p,n in said]
sys.exit(worst)
