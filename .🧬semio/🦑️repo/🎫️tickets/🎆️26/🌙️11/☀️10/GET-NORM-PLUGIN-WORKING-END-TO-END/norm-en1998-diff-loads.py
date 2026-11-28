import re,os,sys
__file__=os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])),'norm-plumb.py')
exec(open(__file__,encoding='utf8').read())
exec(open(os.path.join(os.path.dirname(__file__),'norm-diff-rows-lib.py'),encoding='utf8').read())
V='️'
fam='🫨️en1998'
diff=f'{NORM}/🗿️artifacts/{fam}/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff'
rows=diff+'/🧱️rows'
crate='semio-s-artifact-norm-en1998-diff-rows-loads'
ap=rows+'/🏭️assets/🦀️.rs'
t=open(ap,encoding='utf8').read()
hdr_end=t.index('/// 🔑️') if '/// 🔑️' in t else 0
hdr=t[:t.index('\n\n',t.index('extern crate semio_framework_value_derive'))+2]
its=items(t[len(hdr):])
def own(i):
    m=re.search(r'Key extractor of the foreign `(\w+)` rows',i)
    return m.group(1) if m else row_of(i)
mv=[i for i in its if own(i)=='En1998VariableAction'];keep=[i for i in its if i not in mv]
assert len(mv)==4,len(mv)
names=[]
for i in mv:
    for m in re.finditer(r'pub (?:struct )?(En1998\w+)(?= of| \{|;)',i):names.append(m.group(1))
    for m in re.finditer(r'(?:removal|insertion|relocation|modification): (\w+)',i):names.append(m.group(1))
names=list(dict.fromkeys(names))
d=rows+'/📊'+V+'loads'
os.makedirs(d+'/📦️packages/🦀️rust',exist_ok=True)
open(d+'/🦀️.rs','w',encoding='utf8').write(hdr.replace('(assets)','(loads)').replace('of 6 document','of 1 document')+'\n'.join(mv)+'\n')
open(ap,'w',encoding='utf8').write(hdr+'use semio_s_artifact_norm_en1998_diff_rows_loads::{'+', '.join(n for n in names if n.endswith('Delta'))+'};\n\n'+'\n'.join(keep)+'\n')
for g in ['buildings','bridges']:
    p=rows+'/'+('🏢' if g=='buildings' else '🌉')+V+g+'/🦀️.rs'
    s=open(p,encoding='utf8').read()
    i=s.index('\n\n',s.index('extern crate semio_framework_value_derive'))+2
    open(p,'w',encoding='utf8').write(s[:i]+'use semio_s_artifact_norm_en1998_diff_rows_loads::En1998VariableActionDelta;\n\n'+s[i:])
src=open(rows+'/🏭️assets/📦️packages/🦀️rust/Cargo.toml',encoding='utf8').read()
open(d+'/📦️packages/🦀️rust/Cargo.toml','w',encoding='utf8').write(src.replace('rows-assets','rows-loads').replace('(assets)','(loads)'))
for g,e in [('buildings','🏢'),('bridges','🌉'),('assets','🏭')]:
    mp=rows+'/'+e+V+g+'/📦️packages/🦀️rust/Cargo.toml';m=open(mp,encoding='utf8').read()
    m=m.replace('[dependencies]\n','[dependencies]\n'+crate+' = { workspace = true }\n',1).replace('test-support = ["dep:serde"','test-support = ["dep:serde", "'+crate+'/test-support"',1)
    open(mp,'w',encoding='utf8').write(m)
# residual exports
rp=diff+'/🦀️.rs';r=open(rp,encoding='utf8').read()
r=r.replace('//#endregion 🧱️RowGroups','pub use semio_s_artifact_norm_en1998_diff_rows_loads::{'+', '.join(n for n in names if n.endswith(('Delta','Patch','DeltaKey')))+'};\n//#endregion 🧱️RowGroups',1)
# remove moved names from assets export line
def fix(m):
    line=m.group(0)
    for n in names:line=re.sub(r'\b%s, '%n,'',line);line=re.sub(r', %s\b'%n,'',line)
    return line
r=re.sub(r'pub use semio_s_artifact_norm_en1998_diff_rows_assets::\{[^}]*\};',fix,r)
open(rp,'w',encoding='utf8').write(r)
plumb_rows(fam,'en1998','semio-s-artifact-norm-en1998-diff',[(crate,'📊'+V+'loads')],diff)
# lock deps of the three dependents
for lp in LOCKS(fam):
    edit_lock(lp,{},{f'semio-s-artifact-norm-en1998-diff-rows-{g}':([crate],[]) for g in ['buildings','bridges','assets']})
for lp in [R+'/🌎️hub/Cargo.lock',NORM+'/🏭️bridge/Cargo.lock']:
    edit_lock(lp,{},{crate:([],['serde'])})
print(names)
