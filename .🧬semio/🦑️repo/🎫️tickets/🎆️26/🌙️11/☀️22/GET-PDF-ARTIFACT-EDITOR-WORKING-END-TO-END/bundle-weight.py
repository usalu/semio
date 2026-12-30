"""⚖️ Estimates what a bundle holds: longest lines and counts of telling library markers."""
import re,sys
for p in sys.argv[1:]:
    s=open(p,encoding='utf8').read();L=sorted(((len(l),i) for i,l in enumerate(s.split('\n'))),reverse=True)[:8]
    print(p[-40:],len(s),L)
    lines=s.split('\n')
    for n,i in L: print('   ',n,lines[i][:140].replace('\n',' '))
    for m in ('WebGLRenderer','ReactDOM','xlsx','katex','typst','lucide','base64,','ProseMirror','codemirror','#region','sourceURL','createElement('): print('   ',m,s.count(m),end=';')
    print()
