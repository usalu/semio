"""H191: decides the ambiguous test files by syntax. usage: analyze-dom.py <gen.json> <out.json>
Per file: strip comments, string and template text; a DOM global in the remaining code (file, then one level of relative imports) is evidence of a DOM.
  dom      unguarded DOM global in code (or testing-library/jsdom/happy-dom import, or an environment pragma)
  guarded  DOM global only behind `typeof <global>` (needs no DOM): unclear, goes to a worker run
  import   DOM global only in a relative import (one level), unguarded: unclear, goes to a worker run
  none     no DOM global in code of the file or its imports: node"""
import json,os,re,sys
R="/Users/ueli/Documents/semio"
GLOBALS=r"document|window|HTML[A-Za-z]*Element|SVG[A-Za-z]*Element|localStorage|sessionStorage|getComputedStyle|DOMParser|MutationObserver|ResizeObserver|IntersectionObserver|matchMedia|requestAnimationFrame|cancelAnimationFrame|Element|MouseEvent|KeyboardEvent|PointerEvent|DocumentFragment"
USE=re.compile(r"(?<![\w$.])(?:"+GLOBALS+r")\b")
GUARD=re.compile(r"typeof\s+(?:"+GLOBALS+r")\b")
STRONG=re.compile(r"@vitest-environment\s+(jsdom|happy-dom)|from\s*[\"'](@testing-library/[a-z-]+|jsdom|happy-dom|react-dom(/[a-z-]+)?)[\"']|GlobalRegistrator")
IMPORT=re.compile(r"""(?:from|import)\s*\(?\s*["'](\.{1,2}/[^"']+)["']""")
def strip(t):
    out=[];i=0;n=len(t)
    while i<n:
        c=t[i]
        if t.startswith("//",i):
            j=t.find("\n",i);i=n if j<0 else j
        elif t.startswith("/*",i):
            j=t.find("*/",i+2);i=n if j<0 else j+2
        elif c in "\"'":
            j=i+1
            while j<n and t[j]!=c and t[j]!="\n":j+=2 if t[j]=="\\" else 1
            out.append(c+c);i=j+1
        elif c=="`":
            j=i+1;buf=[]
            while j<n and t[j]!="`":
                if t[j]=="\\":j+=2;continue
                if t.startswith("${",j):
                    d=1;k=j+2
                    while k<n and d:
                        d+=t[k]=="{";d-=t[k]=="}";k+=1
                    buf.append(" "+t[j+2:k-1]+" ");j=k;continue
                j+=1
            out.append("``"+"".join(buf));i=j+1
        else:out.append(c);i+=1
    return "".join(out)
def uses(code):
    free=GUARD.sub("",code)
    return bool(USE.search(free)),bool(USE.search(code)) and not USE.search(free)
def resolve(base,spec):
    p=os.path.normpath(os.path.join(os.path.dirname(base),spec))
    for c in [p]+[p+e for e in (".ts",".tsx",".mts",".js",".mjs")]+[os.path.join(p,"🟦️.ts"),os.path.join(p,"🟦️.tsx")]:
        if os.path.isfile(os.path.join(R,c)):return c
def read(p):return open(os.path.join(R,p),encoding="utf8",errors="ignore").read()
def classify(p):
    raw=read(p)
    if STRONG.search(raw):return "dom","strong"
    code=strip(raw);u,g=uses(code)
    if u:return "dom","code"
    imported=[]
    for m in IMPORT.finditer(raw):
        r=resolve(p,m.group(1))
        if r:imported.append(r)
    iu=False;ig=g
    for r in imported:
        try:c=strip(read(r))
        except Exception:continue
        a,b=uses(c);iu|=a;ig|=b
    if iu:return "import","unguarded in an import"
    if ig:return "guarded","typeof guard only"
    return "none",""
gen=json.load(open(sys.argv[1]))
res={}
for p,why in gen["ambiguous"]:
    k,d=classify(p);res[p]={"reason":why,"verdict":k,"detail":d}
json.dump(res,open(sys.argv[2],"w"),ensure_ascii=False,indent=1)
import collections
print(collections.Counter((v["reason"][:6],v["verdict"]) for v in res.values()))
