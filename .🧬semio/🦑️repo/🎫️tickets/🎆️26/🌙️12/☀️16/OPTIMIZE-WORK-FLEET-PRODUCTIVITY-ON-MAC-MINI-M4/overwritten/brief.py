import sys
exec(open('viewlib.py').read())
A=json.load(open('ana3.json'))
idx=[i for i,o in enumerate(A) if o['ids']]
lo,hi=int(sys.argv[1]),int(sys.argv[2])
for i in idx[lo:hi]:
    o=A[i];r=o['row']
    ch=chain(r[8]);k=[j for j,c in enumerate(ch) if c[5]==r[6]]
    j=k[-1] if k else 0
    print('##',i,r[8][-95:])
    print('  gone',len(o['gone']),'/',o['nadded'],'loser',o['loser'],T(o['loserhlc']),r[6][:8],'<-',(o['parent'] or '')[:8],'| winner',o['winner'],o['wsha'][:8],'base',(o['wbase'] or 'NONE')[:8],'head',r[7][:8])
    print('  chain:',' > '.join(f"{T(c[0])[3:]} {c[1][3:]} {c[3]}" for c in ch[max(0,j-1):j+7]))
    print('  ids:',list(o['ids'])[:10])
    for g in o['gone'][:3]: print('   -',g[:150])
