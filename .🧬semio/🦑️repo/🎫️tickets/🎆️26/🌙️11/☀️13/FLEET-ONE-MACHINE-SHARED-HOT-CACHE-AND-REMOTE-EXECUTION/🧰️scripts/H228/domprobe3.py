import json,sys,re,collections,os
T,G,POL=sys.argv[1:4]
src=open(T+'/🧰️scripts/H191/analyze-dom.py').read().split("gen=json.load")[0]
ns={};exec(src,ns)
pol=json.load(open(POL));owners=json.load(open(G+'/owners.json'))['owners']
def old(f):
    best=None
    for row in pol['declarations']:
        if row['runner']!='vitest':continue
        for p in row['paths']:
            if f==p or f.startswith(p+'/'):
                if best is None or len(p)>best[0]:best=(len(p),row['environment'])
    return best and best[1]
BR=re.compile(r'@vitest-environment\s+browser|from\s*["\'](@vitest/browser[a-z/-]*|playwright[a-z/-]*)["\']')
G1=r"HTML[A-Za-z]*Element|SVG[A-Za-z]*Element|localStorage|sessionStorage|getComputedStyle|DOMParser|MutationObserver|ResizeObserver|IntersectionObserver|matchMedia|requestAnimationFrame|cancelAnimationFrame|MouseEvent|KeyboardEvent|PointerEvent|DocumentFragment"
G2=r"document\.(?:createElement|createElementNS|createTextNode|createEvent|querySelector|querySelectorAll|getElementById|getElementsBy\w+|body|head|documentElement|activeElement|addEventListener|removeEventListener|title|cookie|hidden)|window\.(?:addEventListener|removeEventListener|innerWidth|innerHeight|devicePixelRatio|location|navigator|dispatchEvent|scrollTo|open|history)|navigator\.|globalThis\.(?:window|document)"
variants={'v1':r"(?<![\w$.])(?:"+G1+r")\b|(?<![\w$.])(?:"+G2+")",
 'v2':r"(?<![\w$.])(?:"+G1+r")\b|(?<![\w$.])(?:"+G2+r")|(?<![\w$.])(?:window|document)\s*=[^=]"}
rows=[l.rstrip('\n').split('\t') for l in open(G+'/tests.tsv',encoding='utf8')]
for name,pat in variants.items():
    U=re.compile(pat);c=collections.Counter()
    for f,imp in rows:
        if imp!='vitest' or f in owners: continue
        o=old(f);raw=ns['read'](f)
        if BR.search(raw):new='browser'
        elif ns['STRONG'].search(raw):new='dom'
        else:
            free=ns['GUARD'].sub('',ns['strip'](raw));new='dom' if U.search(free) else 'node'
        c[(o,new)]+=1
    print(name,sorted(c.items(),key=str))
