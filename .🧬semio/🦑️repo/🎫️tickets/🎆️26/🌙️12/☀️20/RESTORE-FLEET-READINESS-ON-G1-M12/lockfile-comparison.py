from pathlib import Path
import tomllib
root=Path.cwd()
pairs=[('.cache/f/lost/1797780400249-3fb4549a1143/Cargo.lock','Cargo.lock'),('.cache/f/lost/1797763817123-a405f57e9a05/Cargo.lock','Cargo.lock'),('.cache/f/lost/1797766574400-43c61363835e/Cargo.lock','Cargo.lock'),('.cache/f/lost/1797763223052-38b814ada895/Cargo.lock','🌎️hub/Cargo.lock')]
def load(path):
    obj=tomllib.loads((root/path).read_text())
    return {(p['name'],p['version'],p.get('source')):p for p in obj['package']}
lines=['# Retained Cargo Lockfile Comparisons','','Read-only structural comparison of retained and current package records. Differences may be legitimate later resolution; no lockfile was changed.','']
for old,new in pairs:
    a,b=load(old),load(new)
    lines.extend(['## '+old+' → '+new,''])
    for key in sorted(a.keys()&b.keys(),key=str):
        x,y=a[key],b[key]
        if x==y:continue
        removed=sorted(set(x.get('dependencies',[]))-set(y.get('dependencies',[])))
        added=sorted(set(y.get('dependencies',[]))-set(x.get('dependencies',[])))
        other=sorted(k for k in set(x)|set(y) if k!='dependencies' and x.get(k)!=y.get(k))
        lines.append('- '+str(key)+': removed dependencies '+repr(removed)+'; added dependencies '+repr(added)+'; other changed fields '+repr(other))
    lines.append('')
Path(__file__).with_name('lockfile-comparison.md').write_text('\n'.join(lines))
print('compared',len(pairs),'pairs')
