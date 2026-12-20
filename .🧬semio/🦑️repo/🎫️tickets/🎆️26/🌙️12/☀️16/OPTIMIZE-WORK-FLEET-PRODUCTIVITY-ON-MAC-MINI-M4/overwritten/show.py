import sys
exec(open('viewlib.py').read())
A=json.load(open('ana2.json'))
i=int(sys.argv[1]);o=A[i];r=o['row']
print(i,r[8][-140:]);print('loser',o['loser'],T(o['loserhlc']),r[6][:8],'parent',(o['parent'] or '')[:8],'| winner',o['winner'],o['wsha'][:8],'base',(o['wbase'] or 'NONE')[:8],'| head',r[7][:8])
for c in chain(r[8])[-12:]: print('  ',T(c[0]),c[1],c[2],c[3],c[4])
print('missing ids:',list(o['missing'])[:25])
n=int(sys.argv[2]) if len(sys.argv)>2 else 12
for g in o['gone'][:n]: print('  -',g[:200])
