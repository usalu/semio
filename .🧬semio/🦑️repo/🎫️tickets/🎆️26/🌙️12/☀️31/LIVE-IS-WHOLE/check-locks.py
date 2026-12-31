import json,os,re,sys
S=os.path.expanduser('~/.local/share/semio/')+sys.argv[1]+'/';d=json.load(open(S+'stage.json'));P=list(d['bases'])
def pk(t):
    r={}
    for b in t.split('[[package]]')[1:]:
        g=lambda k:(re.search('\n'+k+' = "([^"]+)"',b) or [None,None])[1]
        r[(g('name'),g('version'))]=(g('source'),g('checksum'))
    return r
a=x=c=o=q=0
for p in P:
    A,B=pk(open(p).read()),pk(open(S+'tree/'+p).read());E=lambda m:{k:v for k,v in m.items() if v[0]}
    a+=len(E(B).keys()-E(A).keys());x+=len(E(A).keys()-E(B).keys());c+=sum(E(A)[k]!=E(B)[k] for k in E(A).keys()&E(B).keys());o+=len([k for k in B.keys()-A.keys() if not B[k][0]]);q+=len([k for k in A.keys()-B.keys() if not A[k][0]])
ok=all(p.endswith('Cargo.lock') and '🦑️repo/' not in p for p in P) and not d.get('deletes') and None not in d['bases'].values() and a==x==c==0 and (q==0 or '--removes' in sys.argv)
print(len(P),'files | outside added',a,'removed',x,'changed',c,'| own added',o,'removed',q,'|','OK' if ok else 'NOT AS EXPECTED');sys.exit(0 if ok else 1)
