from pathlib import Path
import json
root=Path.cwd()
current=root/'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json'
old=['.cache/f/lost/1797782219121-464057ae86b0/🔣️.json','.cache/f/lost/1797780998045-6441a9eb370e/🔣️.json','.cache/f/lost/1797774755169-d2aa9c14e81d/🔣️.json','.cache/f/lost/1797765827681-0114a0a632fb/🔣️.json']
b=json.loads(current.read_text())
def compare(a,b,path=''):
    if isinstance(a,dict) and isinstance(b,dict):
        for k in sorted(a):
            child=path+'/'+k
            if k not in b:yield ('missing-key',child,a[k])
            else:yield from compare(a[k],b[k],child)
    elif isinstance(a,list) and isinstance(b,list):
        encoded={json.dumps(v,sort_keys=True,ensure_ascii=False) for v in b}
        for v in a:
            if json.dumps(v,sort_keys=True,ensure_ascii=False) not in encoded:yield ('missing-array-value',path,v)
    elif a!=b:yield ('changed-value',path,{'old':a,'new':b})
lines=['# Retained Remote Operation Schema Comparisons','','Read-only parsed comparisons against the current tree. Array values are compared as sets of complete values, so a changed object appears as a missing value; differences do not by themselves establish which version should win.','']
for p in old:
    rows=list(compare(json.loads((root/p).read_text()),b));lines.extend(['## '+p,'','Differences: '+str(len(rows)),''])
    for kind,path,value in rows:
        text=json.dumps(value,ensure_ascii=False,sort_keys=True)
        if len(text)>800:text=text[:800]+'…'
        lines.append('- '+kind+' '+path+': '+text)
    lines.append('')
Path(__file__).with_name('remote-schema-comparison.md').write_text('\n'.join(lines))
print('compared',len(old),'schemas')
