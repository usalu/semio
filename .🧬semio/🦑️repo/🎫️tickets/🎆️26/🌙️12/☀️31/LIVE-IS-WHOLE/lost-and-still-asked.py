"""🪝️ Of the texts replaced from an older base (worker-readiness' list): which declared names went with them that the file on live no longer declares and that some other file on live still uses. Reads the store and live only; one search through the three busiest folders. Usage, from the checkout root: python3 -I lost-and-still-asked.py"""
import collections,os,re,subprocess
B='/Users/Shared/semio-store/v1/blobs/';D=re.compile(r'\b(?:pub(?:\([a-z]+\))? |export |declare |async |unsafe |const )*(?:fn|struct|enum|trait|type|function\*?|class|interface|const|static|mod)\s+(\w{4,})')
names=collections.defaultdict(set);N=0
for l in open(os.path.expanduser('~/.local/share/semio/own-texts-record/lost-to-an-older-base-2027-01-01.tsv'),encoding='utf8'):
    r=l.rstrip('\n').split('\t')
    if 'lines lacking' not in r[6] or not r[7].endswith(('.rs','.ts','.tsx','.mjs')):continue
    f=B+r[5][:2]+'/'+r[5];N+=1
    if not os.path.exists(f) or not os.path.isfile(r[7]):print('not judged',r[7][-80:]);continue
    live=open(r[7],encoding='utf8').read()
    for n in set(D.findall(open(f,encoding='utf8').read())):
        if not re.search(r'\b'+n+r'\b',live):names[n].add((r[7],r[2],r[1],r[0][-8:]))
print(N,'source files with lacking lines;',len(names),'declared names gone from their file')
if names:
    F=['🧰️framework/🛍️products/💻️os/🔨️modules','🧰️framework/🔨️modules','🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library'];U=collections.defaultdict(set)
    o=subprocess.run(['git','--no-optional-locks','-c','core.quotepath=off','grep','-nowF',*[x for n in sorted(names) for x in('-e',n)],'--',*[f+'/*'+e for f in F for e in('.rs','.ts','.tsx','.mjs')]],capture_output=True,text=True,timeout=150).stdout
    for l in o.split('\n'):
        if l.count(':')>=2:p,_,n=l.split(':',2);U[n].add(p)
    for n,W in sorted(names.items()):
        for p,whose,by,at in W:
            use=sorted(U[n]-{p});print('STILL ASKED' if use else '  nobody',n,'|',whose+"'s, replaced by",by,at,'|',p[-62:],'|',len(use),[u[-58:] for u in use[:2]] if use else '')
