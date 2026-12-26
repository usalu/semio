import re,collections,json,os
S='✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor'
def rd(r,p):
    try: return open(f'{r}/{S}/{p}',encoding='utf-8').read()
    except OSError: return ''
for r in ('/private/tmp/l2','/private/tmp/l1','/Users/ueli/Documents/semio'):
    cm=rd(r,'🎮️commands/🦀️.rs'); ids=re.findall(r'"(\w+)" as "([\w\-]+)" => \w+::(\w+)',cm)
    names=[i[0] for i in ids]
    app=rd(r,'🖥️app/🦀️.rs'); proofs=[]
    for block in re.findall(r'bounded_first_step_tool_proofs!\s*\{(.*?)\n\s*\}\n',app,re.S):
        m=re.search(r'tools:\s*\[(.*?)\]',block,re.S)
        if m: proofs+=re.findall(r'"(\w+)"',m.group(1))
        else: proofs+=re.findall(r'"(\w+)"\s*=>',block)
    fi=rd(r,'🎞️reserved-import/📂️file/🦀️.rs'); m=re.search(r'const TOOL[^=]*=\s*"(\w+)"',fi)
    if m: proofs.append(m.group(1))
    print('==',r[-12:],'commands',len(names),'proofs',len(proofs))
    for label,seq in (('dup command',names),('dup kebab',[i[1] for i in ids]),('dup variant',[i[2] for i in ids]),('dup proof',proofs)):
        d=[k for k,n in collections.Counter(seq).items() if n>1]
        if d: print('  ',label,d)
    print('   proof without command',sorted(set(proofs)-set(names)))
    print('   command without proof',sorted(set(names)-set(proofs)))
