import re,os,glob,sys
root=sys.argv[1]
low=['🔍️intersection-evaluation-and-measure/🦀️.rs','🔍️intersection-evaluation-and-measure/🎯️nearest-planar/🦀️.rs','🔍️intersection-evaluation-and-measure/✂️line-intersections/🦀️.rs','🩺️healing-exchange-and-tessellation/🦀️.rs','🧱️primitive-and-curve-constructors/🦀️.rs','🧱️primitive-and-curve-constructors/🪢️fit/🦀️.rs','🧵️wire-topology/🦀️.rs','🔎️analysis-session/🦀️.rs','🏷️validation-gate-and-labels/🦀️.rs','🚚️shape-exchange/🦀️.rs','⏱️operation-jobs/🕳️holes/🦀️.rs','⏱️operation-jobs/🔭️queries/🦀️.rs','⏱️operation-jobs/🔭️queries/🔎️scan/🦀️.rs']
up=['📮️native-publication/🦀️.rs','📐️solid-pattern/🦀️.rs','📥️mesh-publication/🦀️.rs','🚚️stepped-mesh-exchange/🦀️.rs','📦️planar-volume/🦀️.rs','🖼️primitive-preview/🦀️.rs','🔀️boolean-transform-and-copy/🦀️.rs','🔌️brep-kernel-implementation/🦀️.rs','⏱️operation-jobs/🦀️.rs','⏱️operation-jobs/🪜️staged/🦀️.rs','🧠️brep-session-state/🦀️.rs','🧹️retirement/🦀️.rs','🦀️.rs']
def fns(f):
    return re.findall(r'^\s*(?:pub(?:\([a-z]+\))? )?(?:const )?fn (\w+)',open(os.path.join(root,f)).read(),re.M)
U={}
for f in up:
    for n in fns(f): U.setdefault(n,[]).append(f)
L={}
for f in low:
    if not os.path.exists(os.path.join(root,f)): continue
    for n in fns(f): L.setdefault(n,[]).append(f)
print('--- lower -> upper')
for f in low:
    p=os.path.join(root,f)
    if not os.path.exists(p): continue
    for i,l in enumerate(open(p).read().split('\n'),1):
        if l.strip().startswith('//'): continue
        for m in re.finditer(r'(?:(\bself|\bbrep|\bkernel|Self|Brep)(?:\.|::))(\w+)',l):
            if m[2] in U and m[2] not in L: print(f,i,m[1],m[2],U[m[2]])
print('--- upper -> lower (methods / free fns)')
used={}
for f in up:
    t=open(os.path.join(root,f)).read()
    for n in L:
        if re.search(r'\b%s\b\s*(::<[^>]*>)?\('%n,t): used.setdefault(n,set()).add(f.split('/')[0]+('/'+f.split('/')[1] if f.count('/')>1 else ''))
for n,s in sorted(used.items()): print(n,L[n][0].split('/')[-2],sorted(s))
