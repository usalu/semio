exec(open('split.py').read().split('for f in sorted')[0])
import json,sys,collections
p=json.load(open(sys.argv[1]));by={n['id']:n for n in p['nodes']};par={c:n['id'] for n in p['nodes'] for c in n.get('children',[])}
def nm(n):
    fn=n['callFrame']['functionName'];m=re.match(r'wasm-function\[(\d+)\]',fn)
    return short(names.get(int(m[1]),'#'+m[1]))[:90] if m else fn+'@'+n['callFrame']['url'].split('/')[-1][-24:]+':'+str(n['callFrame']['lineNumber'])
for key in sys.argv[2:]:
    ch=collections.Counter()
    for s,d in zip(p['samples'],p['timeDeltas'][1:]+[0]):
        if key not in nm(by[s]):continue
        c=par.get(s);out=[]
        while c is not None and len(out)<7:
            out.append(nm(by[c]));c=par.get(c)
        ch['  <  '.join(out)]+=d
    print('==',key,round(sum(ch.values())/1e6,2))
    for k,v in ch.most_common(4):print(' ',round(v/1e6,2),k[:640])
