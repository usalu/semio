import re,sys,os,shutil,subprocess,glob
R='/Users/ueli/Documents/semio/'; T=sys.argv[1]; W=sys.argv[2]
B='🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🔀️boolean'
def parts(p):
    t=open(p).read(); return [x for x in re.split(r'(?m)^(?=diff -ruN |--- a/)',t)]
def files_of(p):
    out=[]
    for m in re.finditer(r'(?m)^--- (\S[^\t\n]*)[^\n]*\n\+\+\+ (\S[^\t\n]*)',open(p).read()):
        for s in (m[1],m[2]):
            if s!='/dev/null': out.append(s.split('/',1)[1])
    return sorted(set(out))
def copy(tree,files):
    for f in files:
        if os.path.exists(R+f) and not os.path.exists(tree+'/'+f):
            os.makedirs(os.path.dirname(tree+'/'+f),exist_ok=True); shutil.copy2(R+f,tree+'/'+f)
p185=T+'/185-boolean-machine.patch'; p189=T+'/189-atomic-publication.patch'
touched=files_of(p185)+files_of(p189)
boolean=[os.path.relpath(f,R) for f in glob.glob(R+B+'/**/*',recursive=True) if os.path.isfile(f)]
for tree in ('a','b'): copy(W+'/'+tree,touched+boolean)
# hunks that go on unchanged, the moved imprint hunks, and the ones redone by hand
text=open(p185).read()
secs=re.split(r'(?m)^(?=--- a/)',text)
keep=''
for s in secs[1:]:
    s=re.sub(r'(?m)^diff -ruN [^\n]*\n','',s)
    name=s.split('\n')[0].split('\t')[0][6:]
    if any(x in name for x in ['📏️aabb-math-and-stage','🏷️classification','🧵️stitch-and-cleanup']) or name==B+'/🦀️.rs': continue
    if '🖇️imprint-face-pairs' in name:
        s=s.replace('🔀️boolean/🖇️','🔀️boolean/🧵️stitch/🖇️')
        head,*hunks=re.split(r'(?m)^(?=@@)',s)
        hunks=[h for h in hunks if '\n+#[cfg(test)]' not in h]
        s=head+''.join(h.replace('pub(super) ','pub ') for h in hunks)
    keep+=s
open(W+'/185-kept.patch','w').write(keep)
def patch(f):
    r=subprocess.run(['patch','-p1','-F0','-E','--no-backup-if-mismatch','-d',W+'/b','-i',f],capture_output=True,text=True)
    if r.returncode: print(r.stdout[-3000:]); sys.exit('rejected '+f)
patch(W+'/185-kept.patch')
# lib by hand
L=W+'/b/'+B+'/🦀️.rs'; s=open(L).read()
def sub(a,b):
    global s
    assert s.count(a)==1,a; s=s.replace(a,b)
sub('create. The general engine plans on deep copies of both operands ([`BooleanJob::new`]), every','create. A boolean runs on private copies of both operands ([`BooleanJob`]), every')
sub('primitives::{make_box, merge_coplanar_planar_faces};','primitives::make_box;')
sub('''    match boolean_job(body, a, b, op, tol, rec)? {
        BooleanAdmission::Answered(id) => Ok(id),
        BooleanAdmission::Job(job) => job.run_to_completion(body, rec),
    }
''','    drive_solid(&mut BooleanJob::new(body, a, b, op, tol, rec)?, body, rec)\n')
sub('/// [`BooleanJob::new`]).','/// [`BooleanJob`]).')
sub('use fast_paths::screen;','#[cfg(test)]\nuse fast_paths::screen;')
sub('#[path = "🪜️stage/🦀️.rs"]\nmod stage;\n','')
sub('pub use stage::BooleanStage;','\n/// 🔀️ A boolean as a nested stage of another operation: the [`BooleanJob`] itself.\npub type BooleanStage = BooleanJob;')
sub('#[cfg(test)]\n#[path = "🧪️tests/🔬️screening/🦀️.rs"]','#[cfg(test)]\n#[path = "🧪️tests/🔬️stepped/🦀️.rs"]\nmod stepped;\n\n#[cfg(test)]\n#[path = "🧪️tests/🔬️screening/🦀️.rs"]')
os.remove(W+'/b/'+B+'/🪜️stage/🦀️.rs')
# imports from the lower crate by actual use
code=lambda t:re.sub(r'//[^\n]*','',t)
nouse=lambda t:re.sub(r'(?m)^\s*(?:pub )?use [^\n]*\n','',t)
rd=lambda p:open(p).read()
base=W+'/b/'+B
low=glob.glob(base+'/🧵️stitch/*/🦀️.rs')+[base+'/🧵️stitch/🦀️.rs']
topsrc=[f for f in glob.glob(base+'/**/🦀️.rs',recursive=True) if not any(x in f for x in ['🧵️stitch/','🧭️arr','🧱️cert','🧪️tests','📦️']) and f!=L]
tests=[f for f in glob.glob(base+'/🧪️tests/*/🦀️.rs') if 'unit' not in f]
def modname(f): return re.search(r'mod (\w+);',[l for l in rd(base+'/🧵️stitch/🦀️.rs').split('#[path = ') if os.path.basename(os.path.dirname(f)) in l][0])[1]
defs={}
for f in low[:-1]:
    for x in re.finditer(r'(?m)^pub (?:fn|struct|enum|const|type) (\w+)',rd(f)): defs[x[1]]=modname(f)
cut=s.index('// #region 🔖️Api')
body=s[cut:]
def own(f):
    t=rd(f); c=code(nouse(t))
    for m in re.finditer(r'(?m)^use super::\w+::\{?([^;}]*)\}?;',t):
        for x in m[1].split(','): c=re.sub(r'(?<![\w.])%s\b'%x.strip(),'',c) if x.strip() else c
    return c
topcode=''.join(own(f) for f in topsrc)+code(nouse(body))
explicit=set()
for f in tests:
    for m in re.finditer(r'(?m)^use super::\w+::\{?([^;}]*)\}?;',rd(f)): explicit|={x.strip() for x in m[1].split(',')}
testcode=code(nouse(''.join(rd(f) for f in tests)))
used=lambda n,t:re.search(r'(?<![\w.])%s\b'%n,t) is not None
public={'BooleanAdjustment','BooleanRefusal','boolean_solid_mesh_preview','model_tolerance'}
kit=code(body[body.index('pub mod testkit'):])
for m in sorted(set(defs.values())):
    body=re.sub(r'(?m)^(?:#\[cfg\([^\n]*\)\]\n)?use %s::[^\n]*\n'%m,'',body)
    mine=[n for n,x in defs.items() if x==m and n not in public and n!='Stage']
    reg=[n for n in mine if used(n,topcode.split('pub mod testkit')[0])]
    k=[n for n in mine if n not in reg and used(n,kit)]
    tst=[n for n in mine if n not in reg+k and used(n,testcode) and n not in explicit]
    fmt=lambda l:'use %s::%s;\n'%(m,l[0] if len(l)==1 else '{'+', '.join(l)+'}') if l else ''
    lines=fmt(reg)+('#[cfg(any(test, feature = "testkit"))]\n'+fmt(k) if k else '')+('#[cfg(test)]\n'+fmt(tst) if tst else '')
    key='use semio_framework_3d_brep_boolean_stitch::%s;\n'%m
    if key in body: body=body.replace(key,key+lines)
    elif lines: body=body.replace('// #region 🔖️Jobs','use semio_framework_3d_brep_boolean_stitch::%s;\n%s\n// #region 🔖️Jobs'%(m,lines))
    if not lines and not used(m,topcode+testcode): body=body.replace(key,'')
body=re.sub(r'\n{3,}','\n\n',body)
s=s[:cut]+body
open(L,'w').write(s)
shutil.copytree(W+'/b',W+'/c')
patch(p189)
# report names the old root imported that the new root no longer does
def names(src):
    out=set()
    for m in re.finditer(r'(?m)^\s*(?:pub )?use ([^\n]*);',src):
        g=re.search(r'\{(.*)\}',m[1])
        for x in (g[1].split(',') if g else [m[1].split('::')[-1]]):
            if x.strip(): out.add(x.strip().split(' as ')[-1])
    return out
orig=names(rd(os.path.dirname(W)+'/boolean-before-split/🦀️.rs'))|{'BooleanOp'}
lib=rd(L); srcs=[L]+topsrc+tests+glob.glob(base+'/🧪️tests/🔬️stepped/🦀️.rs')
for n in sorted(orig):
    for f in sorted(set(srcs)):
        if not os.path.exists(f): continue
        t=rd(f); c=code(nouse(t))
        if re.search(r'(?<![\w.:])%s\b'%n,c) and n not in names(t)|names(lib) and not re.search(r'\b(?:fn|struct|enum|mod|type|const) %s\b'%n,c): print('missing import?',n,os.path.relpath(f,base))
