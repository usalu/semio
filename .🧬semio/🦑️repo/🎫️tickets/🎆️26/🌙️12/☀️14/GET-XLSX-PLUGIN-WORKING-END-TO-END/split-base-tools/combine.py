"""Makes ../combined: integration-7, the split tree and the registration lines. Usage: python -I combine.py"""
import os,re,sys,json,shutil,glob
W=os.path.dirname(os.path.abspath(__file__)); Z='/private/tmp/claude-501/s/738254330466/scratchpad'; OUT=os.environ.get('SPLIT_OUT',Z+'/split-base')
ROOT='/Users/ueli/Documents/semio'; X='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx'
C=OUT+'/combined'
shutil.rmtree(C,ignore_errors=True); os.makedirs(C)
shutil.copytree(os.environ.get('SPLIT_I',Z+'/integration-7/tree'),C+'/tree')
shutil.copytree(OUT+'/tree',C+'/tree',dirs_exist_ok=True)
shutil.copy(Z+'/integration-7/stage.json',C+'/stage.json')
def source(p):
    return C+'/tree/'+p if os.path.exists(C+'/tree/'+p) else ROOT+'/'+p
def edit(p,fn):
    text=open(source(p),encoding='utf-8',newline='').read(); crlf='\r\n' in text
    new=fn(text.replace('\r\n','\n'))
    os.makedirs(os.path.dirname(C+'/tree/'+p),exist_ok=True)
    open(C+'/tree/'+p,'w',encoding='utf-8',newline='').write(new.replace('\n','\r\n') if crlf else new)
def members(text):
    new=sorted(os.path.relpath(p,OUT+'/tree/'+X)[:-len('/Cargo.toml')] for p in glob.glob(OUT+'/tree/'+X+'/**/Cargo.toml',recursive=True))
    lines=text.split('\n'); a=lines.index('members = [')+1; b=lines.index(']',a)
    have=[l.strip().strip(',').strip('"') for l in lines[a:b]]
    lines[a:b]=['    "%s",'%m for m in sorted(set(have)|set(new))]
    return '\n'.join(lines)
edit(X+'/Cargo.toml',members)
REG=json.load(open(OUT+'/registration.json')); REMOVE=json.load(open(OUT+'/removals.json'))
for m,(deps,dev) in REG.items():
    def add(text,deps=deps,dev=dev):
        for header,new in (('[dependencies]',deps),('[dev-dependencies]',dev)):
            if not new: continue
            if header+'\n' not in text: text+='\n'+header+'\n'
            text=text.replace(header+'\n',header+'\n'+''.join(l+'\n' for l in new),1)
        return text
    edit(m,add)
for m,r in REMOVE.items():
    def drop(text,r=r):
        moved=[]
        head,sep,tail=text.partition('[dev-dependencies]\n')
        for d in r['drop']+r['toDev']:
            found=re.search(r'(?m)^%s = .*\n'%re.escape(d),head)
            head=head[:found.start()]+head[found.end():]
            if d in r['toDev']: moved.append(found.group(0))
        return head+sep+''.join(moved)+tail
    edit(m,drop)
