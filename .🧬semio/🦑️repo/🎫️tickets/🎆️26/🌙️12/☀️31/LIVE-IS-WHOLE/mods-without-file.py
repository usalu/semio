"""🧩️ Which module files does live name with `#[path] mod x;` that do not exist? Such a crate cannot compile, no compiler needed to say so, unless a `cfg` hides the line. Reads only the tracked Rust files below the named folder. With hours it asks every two minutes, rings (ends) on a change and prints the new list. Usage, from the checkout root: python3 -I mods-without-file.py <folder> [hours]"""
import os,re,subprocess,sys,time
T=re.compile(r'''//[^\n]*|/\*.*?\*/|#\[path\s*=\s*"[^"]+"\]|b?r(#*)".*?"\1|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])'|\bmod\s+(\w+)\s*\{|[{};]''',re.S)
def named(text):
    """🧩️ (inline modules around it, file) of every `#[path] mod x;`; inside `mod a { … }` Rust looks below the folder `a`. Comments and strings do not count."""
    if 'path' not in text:return []
    out=[];stack=[];path=None
    for t in T.finditer(text):
        g=t.group(0)
        if g.startswith('#[path'):path=re.sub(r'\\u\{([0-9a-fA-F_]+)\}',lambda u:chr(int(u[1].replace('_',''),16)),g.split('"')[1])
        elif t.group(2):stack.append(path or t.group(2));path=None
        elif g=='{':stack.append(None);path=None
        elif g=='}':stack and stack.pop();path=None
        elif g==';':
            if path and '…' not in path and not path.endswith('..'):out.append(([s for s in stack if s],path))
            path=None
    return out
def asks(path,text):
    """🔗️ Every file this Rust text needs: its modules with a path, and what `include!`, `include_str!` and `include_bytes!` take in."""
    d=os.path.dirname(path)
    return {os.path.normpath(os.path.join(d,*i,n)) for i,n in named(text)}|{os.path.normpath(os.path.join(d,x)) for x in re.findall(r'include(?:_str|_bytes)?!\(\s*"([^"…]+[^"….])"',text)}
def absent(folder):
    if not os.path.isdir(folder):sys.exit('NO SUCH FOLDER: '+folder)
    out=set()
    for p in subprocess.run(['git','--no-optional-locks','-c','core.quotepath=off','ls-files','--',folder],capture_output=True,text=True).stdout.split('\n'):
        if p.endswith('.rs') and os.path.isfile(p):
            for inline,m in named(open(p,encoding='utf8',errors='replace').read()):
                q=os.path.normpath(os.path.join(os.path.dirname(p),*inline,m))
                if not os.path.isfile(q):out.add((q,p))
    return out
if __name__=='__main__':
    folder=sys.argv[1];first=absent(folder);end=time.time()+float(sys.argv[2] if len(sys.argv)>2 else 0)*3600;now=first
    while time.time()<end and now==first:time.sleep(120);now=absent(folder)
    print(time.strftime('%T'),len(now),'named and absent',*sorted(f"{q[len(folder)+1:]}  <-  {p.split('/')[-2]}" for q,p in now),sep='\n  ')
