"""Lists the files of ~/.frz/bim-1223e that differ from a sealed root. usage: python3 -I changed-since.py ROOT"""
import os,sys
C=sys.argv[1]; R=os.path.expanduser('~/.frz/bim-1223e')
for d,ds,ns in os.walk(R+'/✏️s/🔌️plugins/🏙️bim'):
    ds[:]=[x for x in ds if x not in('target','node_modules','.cache')]
    for n in ns:
        if n=='.DS_Store' or n.endswith(('~','.orig','.rej')): continue
        p=os.path.join(d,n); q=C+p[len(R):]
        try: same=os.path.getsize(p)==os.path.getsize(q) and open(p,'rb').read()==open(q,'rb').read()
        except FileNotFoundError: same=False
        if not same: print(p[len(R)+1:])
