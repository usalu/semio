"""🩹️ Rewrites git's quoted octal paths in patch headers as plain UTF-8 and dry-runs each patch chain with `patch -p1` on scratch copies."""
import os,re,shutil,subprocess,sys,tempfile
T=os.path.dirname(os.path.abspath(__file__))
def plain(m):
    return m.group(1).encode('latin-1','backslashreplace').decode('unicode_escape').encode('latin-1').decode('utf-8')
chains=[['large-coordinates-1223-framework','regions-origin-1223','large-coordinates-shared-1223'],['predicates-shared-1223'],['import-offset-notice-1223','ifc-units-1223','ifc-units-spatial-for-features']]
for chain in chains:
    texts=[]
    for n in chain:
        p=f'{T}/{n}.patch'
        lines=open(p,encoding='utf-8',newline='').read().split('\n')
        quoted=0
        for i,l in enumerate(lines):
            if l.startswith(('diff --git ','--- "','+++ "','rename ')) and '"' in l:
                lines[i]=re.sub(r'"((?:[^"\\]|\\.)*)"',plain,l); quoted+=1
        t='\n'.join(lines)
        if quoted: open(p,'w',encoding='utf-8',newline='').write(t)
        texts.append((n,t,quoted))
    w=tempfile.mkdtemp()
    for _,t,_ in texts:
        for f in re.findall(r'(?m)^--- a/([^\t\n]+)',t):
            if os.path.isfile(f):
                os.makedirs(os.path.dirname(f'{w}/{f}'),exist_ok=True); shutil.copy(f,f'{w}/{f}')
    for n,t,q in texts:
        r=subprocess.run(['patch','-p1','-f','--no-backup-if-mismatch','-i',f'{T}/{n}.patch'],cwd=w,capture_output=True,text=True)
        files=len(re.findall(r'(?m)^\+\+\+ b/',t)); done=r.stdout.count('patching file')
        bad=[l for l in r.stdout.splitlines() if re.search('FAILED|reject|fuzz|No file|can.t find',l)]
        print(n,'rewrote',q,'exit',r.returncode,'files',done,'/',files,bad[:2])
    shutil.rmtree(w)
