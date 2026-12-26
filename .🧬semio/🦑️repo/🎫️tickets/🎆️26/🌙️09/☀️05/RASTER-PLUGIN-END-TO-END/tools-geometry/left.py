import os, datetime
exec(open('holes.py').read().split("live=files(LIVE)")[0])
live=files(LIVE)
for tree, born in (('/private/tmp/l2n','2026-12-24 14:00'),('/private/tmp/lv','2026-12-24 15:27')):
    born=datetime.datetime.strptime(born,'%Y-%m-%d %H:%M').timestamp()
    miss=sorted(p for p in live-files(tree) if os.path.getmtime(os.path.join(LIVE,p))<born)
    inl2=[p for p in miss if os.path.isfile('/private/tmp/l2/'+p)]
    print(tree,'old-and-missing',len(miss),'of which l2 has',len(inl2))
    for p in (inl2 or miss)[:12]: print('   ',p[-150:])

import shutil
def put(tree,p):
    d=os.path.join(tree,p); os.makedirs(os.path.dirname(d),exist_ok=True)
    if not os.path.exists(d): shutil.copy2(os.path.join(LIVE,p),d); os.utime(d,(datetime.datetime.now().timestamp(),os.path.getmtime(d)))
for p in ('.metadata_never_index','fill.jsonl','shim.mjs'): put('/private/tmp/l2n',p)
born=datetime.datetime(2026,12,24,15,27).timestamp()
split=open(LIVE+'/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/surface-paint-split-on-live.patch',encoding='utf-8').read().splitlines()
removed={l[6:].split('\t')[0] for l,n in zip(split,split[1:]) if l.startswith('--- a/') and n.startswith('+++ /dev/null')}
rest=[p for p in live-files('/private/tmp/lv') if os.path.getmtime(os.path.join(LIVE,p))<born and p not in removed]
for p in rest: put('/private/tmp/lv',p)
print('put 3 root files into l2n; put',len(rest),'into lv; split removals kept out:',len(removed))
