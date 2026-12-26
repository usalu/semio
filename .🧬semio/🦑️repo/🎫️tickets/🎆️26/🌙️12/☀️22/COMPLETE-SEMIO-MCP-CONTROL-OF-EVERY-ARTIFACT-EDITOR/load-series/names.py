"""🏷️ Prints each guest-profile window of a gateway log with function names from the component's name section (build with MODEL_NAMES=1):
names.py <component.wasm> <server.log> [rows]."""
import re,sys,pathlib,collections
exec(pathlib.Path(__file__).with_name('wasm-functions.py').read_text().split("b=open(sys.argv[1]")[0])
b=open(sys.argv[1],'rb').read(); m=max(modules(b),key=len); names={}
for kind,s in sections(m):
    if kind!=0: continue
    n,i=leb(s,0)
    if s[i:i+n]!=b'name': continue
    i+=n
    while i<len(s):
        sub=s[i];size,i=leb(s,i+1);body=s[i:i+size];i+=size
        if sub!=1: continue
        count,j=leb(body,0)
        for _ in range(count):
            index,j=leb(body,j);length,j=leb(body,j);names[index]=body[j:j+length].decode('utf8','replace');j+=length
def short(name):
    name=re.sub(r'::h[0-9a-f]{16}$','',name)
    name=re.sub(r'\$LT\$','<',name).replace('$GT$','>').replace('$u20$',' ').replace('..','::').replace('$C$',',')
    return name[:190]
rows=int(sys.argv[3]) if len(sys.argv)>3 else 14
for number,line in enumerate(l for l in open(sys.argv[2],encoding='utf8',errors='replace') if l.startswith('[guest-profile]') and 'instructions' in l):
    total=int(re.search(r'(\d+) instructions',line).group(1))
    for part,label in (('self','self'),('inclusive','inclusive')):
        match=re.search(part+r' (.*?)(\||$)',line)
        if not match: continue
        print(f'== window {number} {label} of {total}')
        for f,count in re.findall(r'f(\d+)=(\d+)',match.group(1))[:rows]:
            print(f'  {100*int(count)/total:5.1f}%  {short(names.get(int(f),"f"+f))}')
