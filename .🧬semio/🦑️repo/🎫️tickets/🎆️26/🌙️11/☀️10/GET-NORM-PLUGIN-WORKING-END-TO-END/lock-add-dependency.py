"""🔒 Add one dependency line to one local package in the norm, hub and fixture-sweep lock files: lock-add-dependency.py <package> <dependency> [--dev]. --dev writes only the lock file of the norm that owns the package. A dependency that a lock file does not contain is reported as ABSENT (exit 1): then run `metadata --offline` there."""
import glob,os,re,sys
package,dependency=sys.argv[1:3]
dev,absent='--dev' in sys.argv[3:],False
def owns(path): return any(f'\nname = "{package}"\n' in open(m,encoding='utf-8').read() for m in glob.glob(os.path.join(glob.escape(os.path.dirname(path)),'**/Cargo.toml'),recursive=True))
for path in sorted(set(glob.glob('✏️s/🔌️plugins/📕️norm/Cargo.lock')+glob.glob('✏️s/🔌️plugins/📕️norm/🏭️bridge/Cargo.lock')+glob.glob('✏️s/🔌️plugins/📕️norm/🗿️artifacts/*/Cargo.lock')+['🌎️hub/Cargo.lock','✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock'])):
    if dev and ('🗿️artifacts/' not in path or not owns(path)): continue
    text=open(path,encoding='utf-8').read()
    block=re.search(r'\[\[package\]\]\nname = "'+re.escape(package)+r'"\n.*?(?=\n\[\[package\]\]|\Z)',text,re.S)
    if not block or f'\n "{dependency}",' in block[0]: continue
    if f'\nname = "{dependency}"' not in text: print('ABSENT',path); absent=True; continue
    lines=sorted(re.findall(r'^ "([^"]+)",$',block[0],re.M)+[dependency])
    body='dependencies = [\n'+''.join(f' "{line}",\n' for line in lines)+']'
    new=re.sub(r'dependencies = \[\n.*?\]',lambda _:body,block[0],flags=re.S) if 'dependencies = [' in block[0] else block[0].rstrip('\n')+'\n'+body+'\n'
    temporary=path+'.adding'
    with open(temporary,'w',encoding='utf-8') as out: out.write(text[:block.start()]+new+text[block.end():])
    os.replace(temporary,path); print('added',path)
sys.exit(absent)
