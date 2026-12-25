"""🧩️ Overlay of the changes made in ~/.frz/bim-1223e since the backup before the crate splits, for `playground-cycle.sh prepare <base>` with FROM and LIST.
Stops when the base snapshot does not hold the version the change was made on. usage: python3 -I make-splits-overlay.py <base-snapshot> <out-dir>"""
import filecmp,os,shutil,sys
base,out=os.path.abspath(sys.argv[1]),os.path.abspath(sys.argv[2]); new=os.path.expanduser('~/.frz/bim-1223e/'); old=os.path.expanduser('~/.frz/backup-1223/bim-1223e-before-splits/')
KEEP=('.rs','.json','Cargo.toml'); SKIP={'node_modules','target','.cache','dist','__pycache__','🗑️generated'}
def files(root):
    found=set()
    for d,ds,ns in os.walk(root+'✏️s'):
        ds[:]=[x for x in ds if x not in SKIP and not os.path.islink(d+'/'+x)]
        found|={os.path.relpath(d+'/'+n,root) for n in ns if n.endswith(KEEP) or n in('Cargo.lock','📜️script.ts') and '🏙️bim/🗿️artifacts/🏢️model' in d or n=='📜️script.ts' and ('🗿️artifacts/🖋️dxf/' in d or '🗿️artifacts/📖️pdf/' in d)}
    return found
same=lambda a,b:os.path.isfile(a) and os.path.isfile(b) and filecmp.cmp(a,b,False)
N,O=files(new),files(old); shutil.rmtree(out,ignore_errors=True); os.makedirs(out+'/tree'); listed=[]; bad=[]
for p in sorted(N|O):
    if p in N and same(new+p,old+p): continue
    if p.endswith(('Cargo.lock','📜️script.ts')) and p not in O:
        if same(new+p,base+'/'+p): continue
    elif p in O and not same(old+p,base+'/'+p): bad.append(p); continue
    elif p not in O and os.path.isfile(base+'/'+p) and not same(new+p,base+'/'+p): bad.append(p); continue
    if p in N: os.makedirs(os.path.dirname(out+'/tree/'+p),exist_ok=True); shutil.copy2(new+p,out+'/tree/'+p)
    listed.append(p)
open(out+'/list.txt','w',encoding='utf8').write(''.join(p+'\n' for p in listed))
print('[splits]',len(listed),'files,',sum(p not in N for p in listed),'removed,',sum(p not in O for p in listed),'new or not in the backup'); [print('  ',p.split('✳️any/')[-1][-110:]) for p in listed]
if bad: sys.exit('[splits] the base holds another version:\n'+'\n'.join(bad))
