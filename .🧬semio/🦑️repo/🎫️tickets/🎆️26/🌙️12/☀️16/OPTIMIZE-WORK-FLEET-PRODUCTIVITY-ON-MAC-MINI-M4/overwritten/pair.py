import sys,json,difflib
exec(open('viewlib.py').read())
B=json.load(open('blind.json'))
key=sys.argv[1]
for o in B:
    r=o['row']
    if r[4].endswith(key):
        print(r[4][-110:],'loser',r[2],r[5][:8],'winner',r[1],r[6][:8],'parent',o['parent'][:8] if o['parent'] else None,'head',o['head_sha'][:8],'disk=head',o['disk_is_head'])
        for c in chain(r[4])[-8:]:print('  ',T(c[0]),c[1],c[2],c[3],c[4])
        P,L,W=txt(o['parent']) if o['parent'] else '',txt(r[5]),txt(r[6])
        print('=== parent->loser');[print(l[:230]) for l in difflib.unified_diff(P.splitlines(),L.splitlines(),lineterm='',n=0) if not l.startswith(('---','+++','@@'))]
        print('=== loser->winner');[print(l[:230]) for l in difflib.unified_diff(L.splitlines(),W.splitlines(),lineterm='',n=0) if not l.startswith(('---','+++','@@'))]
