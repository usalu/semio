"""🎯 Moves the named queue ids to the queue head in the given order, keeping all other lines in place. usage: head.py QUEUE ID..."""
import sys,os
q=sys.argv[1];want=sys.argv[2:];L=open(q).read().splitlines()
top={};rest=[]
for l in L:
    p=l.split()
    if p and p[0] in want and p[0] not in top: top[p[0]]=l
    else: rest.append(l)
open(q+'.tmp','w').write('\n'.join([top[w] for w in want if w in top]+rest)+'\n');os.replace(q+'.tmp',q)
print(' '.join(w for w in want if w in top))
