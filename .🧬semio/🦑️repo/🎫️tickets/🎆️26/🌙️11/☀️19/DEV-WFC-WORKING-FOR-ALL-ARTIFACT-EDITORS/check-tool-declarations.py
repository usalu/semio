"""🧮️ Lists, per wfc editor, retained tool ids that no command or action declaration names (describe refuses such a proof)."""
import re,glob,os
A='✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/';E='/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/'
for a in ['🖼️bitmap','🔲️grid2d','◻️2d','🧱️grid3d','🧊️3d']:
    text={}
    for d,_,fs in os.walk(A+a+E):
        if '🧪️' in d or '📦️packages' in d: continue
        for f in fs:
            if f.endswith('.rs'): text[os.path.join(d,f)]=open(os.path.join(d,f),encoding='utf-8').read()
    allsrc='\n'.join(text.values())
    consts=dict(re.findall(r'const (\w+): &(?:\'static )?str = "([^"]+)"',allsrc))
    val=lambda t: t[1:-1] if t.startswith('"') else consts.get(t.split('::')[-1],'?'+t)
    tok=r'("[^"]+"|[\w:]+)'
    rosters={m[1]:[val(t) for t in re.findall(tok,re.sub(r'//.*','',m[2]))] for m in re.finditer(r'const (\w*(?:TOOL_IDS|TOOL_JOB_IDS)\w*): [^=]*= &?\[(.*?)\];',allsrc,re.S)}
    declared={val(t) for t in re.findall(r'(?:\bcommand|CommandDefinition::\w+|ActionDefinition::\w+|\baction|_action|_command)\(\s*'+tok+r'\s*,',allsrc)}
    proofs=[val(t) for b in re.findall(r'bounded_first_step_tool_proofs!\s*[\{\(](.*?)\n\s*[\}\)]',allsrc,re.S) for t in re.findall(r'"[^"]+"',b)]
    print('==',a,{k:len(v) for k,v in rosters.items()},'declared',len(declared),'proof strings',len(proofs))
    for k,v in rosters.items(): print('  ',k,'undeclared:',[x for x in v if x not in declared],'duplicates:',sorted({x for x in v if v.count(x)>1}))
    ids={x for v in rosters.values() for x in v}
    print('   roster ids without proof string:',sorted(x for x in ids if x not in proofs)[:40])
