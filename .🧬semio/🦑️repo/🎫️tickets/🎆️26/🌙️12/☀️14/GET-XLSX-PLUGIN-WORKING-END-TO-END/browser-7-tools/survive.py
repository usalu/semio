import json,difflib,os
Z='/private/tmp/claude-501/s/738254330466/scratchpad';R='/Users/ueli/Documents/semio'
def lines(p): return open(p).read().replace('\r\n','\n').split('\n')
for rel in json.load(open('chosen.json')):
    s=f'{Z}/integration-7/tree/{rel}'
    if not os.path.exists(s): continue
    b=f'{Z}/integration-7/base/{rel}';base=lines(b if os.path.exists(b) else f'{R}/{rel}');mine=lines(s);out=lines(f'{Z}/browser-7/tree/{rel}')
    added=[l[1:] for l in difflib.unified_diff(base,mine,lineterm='',n=0) if l[:1]=='+' and l[:3]!='+++']
    missing=[l for l in added if l.strip() and l not in out]
    print(rel.split('/')[-2],'added',len(added),'missing',len(missing))
    for l in missing: print('    ',l.strip()[:260])
