import re,glob
B='/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🔀️boolean'
low=[B+'/🧵️stitch/🦀️.rs']+glob.glob(B+'/🧵️stitch/*/🦀️.rs')
top=[f for f in glob.glob(B+'/**/🦀️.rs',recursive=True) if not any(x in f for x in ['🧵️stitch/','🧭️arr','🧱️cert','🔬️unit','stepped-imprint','📦️'])]
t=re.sub(r'//[^\n]*','',''.join(open(f).read() for f in top))
own=set(re.findall(r'\bfn (\w+)',t))
for f in low:
    s=open(f).read()
    for n in re.findall(r'^ {4}(?:const )?fn (\w+)',s,re.M):
        if re.search(r'(\.|::)%s\b\('%n,t): print('private method maybe used by top:',n,f.split('stitch/')[-1],'(top has own)' if n in own else '')
    for n in re.findall(r'^(?:fn|struct|enum|const|type) (\w+)',s,re.M):
        if re.search(r'\b%s\b'%n,t): print('private item maybe used by top:',n,f.split('stitch/')[-1],'(top has own)' if n in own else '')
    for m in re.finditer(r'^(?:pub )?struct (\w+)[^\n{]*\{(.*?)^\}',s,re.M|re.S):
        for fld in re.findall(r'^ {4}(\w+):',m[2],re.M):
            if re.search(r'^pub struct %s\b'%m[1],s,re.M) and re.search(r'\b(job|state|containment|probe|cross|imprint|input|target|cursor|progress)\.%s\b(?!\()'%fld,t): print('private field maybe:',m[1],fld)
