import json,sys,re
D='/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/📖️documents/🧪️tests/'
def rewrite(args):
    head,tail=(args[:args.index('--')],args[args.index('--'):]) if '--' in args else (args,[])
    out=[];skip=False
    for word in head:
        if skip: skip=False; continue
        if word=='--graph-policy': skip=True; continue
        if word.startswith('--graph-policy='): continue
        out.append(word)
    return out+['--graph-policy=current']+tail
def policy(args,env):
    value=env.get('SEMIO_BUILD_GRAPH_POLICY')
    head=args[:args.index('--')] if '--' in args else args
    seen=[]
    i=0
    while i<len(head):
        w=head[i]
        if w=='--graph-policy': seen.append(head[i+1] if i+1<len(head) else ''); i+=1
        elif w.startswith('--graph-policy='): seen.append(w.split('=',1)[1])
        i+=1
    if len(seen)>1: return None
    return seen[0] if seen else value
def seals(args,env):
    if '--' in args: return False
    return policy(args,env)=='fresh' and not any(re.match(r'--(?!graph-policy|tool|json|file|language|workers)',w) for w in args if w.startswith('--') and w!='--graph-policy')
bad=0
for row in json.load(open(D+'current-policy-arguments.json')):
    if rewrite(row['args'])!=row['expected']: bad+=1; print('rewrite mismatch',row)
for row in json.load(open(D+'request-ingress.json')):
    if row.get('seals',False)!=seals(row['args'],row.get('environment',{})) and row['args'][0] in ('show','graph','inputs'):
        bad+=1; print('seals mismatch',row)
print('mismatches',bad); sys.exit(1 if bad else 0)
