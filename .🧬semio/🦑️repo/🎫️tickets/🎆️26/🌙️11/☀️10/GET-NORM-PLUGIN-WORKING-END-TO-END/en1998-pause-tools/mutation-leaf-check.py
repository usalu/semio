import json,re,pathlib,collections
A=pathlib.Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts')
tot=0
for M in A.glob('*/🏅️standards/*/🪆️subsets/*/🧬️schema/🧬️mutations'):
    tags=collections.defaultdict(list); n=0
    for j in M.rglob('🔣️.json'):
        try: o=json.loads(j.read_text())
        except Exception as e: print('JSON',j,e); continue
        if not isinstance(o,dict) or 'semanticKind' not in o: continue
        d=j.parent; n+=1; r=(d/'🦀️.rs'); bad=[]
        if o['owner']!=str(d): bad.append('owner '+o['owner'][-90:])
        k=o['semanticKind']
        if not d.name.endswith(k): bad.append('kind '+k)
        if o['aggregateVariant']!=''.join(p.capitalize() for p in k.split('-')): bad.append('variant '+o['aggregateVariant'])
        if not (d/o['payloadSchema']).is_file(): bad.append('payload schema')
        if o['emoji'] and not d.name.startswith(o['emoji']): bad.append('emoji '+o['emoji'])
        t=r.read_text() if r.is_file() else ''
        for w in (f'pub struct {o["aggregateVariant"]}',f'kind: "{k}"',f'record: "{o["aggregateVariant"]}"'):
            if t and w not in t: bad.append('rust lacks '+w)
        if not t: bad.append('no rust')
        tags[o['binaryTag']].append(k)
        if bad: print(M.parts[4],d.name,bad)
    dup={t:k for t,k in tags.items() if t is not None and len(k)>1}
    print(M.parts[4],n,'leaves; duplicate tags',dup); tot+=n
print(tot)
