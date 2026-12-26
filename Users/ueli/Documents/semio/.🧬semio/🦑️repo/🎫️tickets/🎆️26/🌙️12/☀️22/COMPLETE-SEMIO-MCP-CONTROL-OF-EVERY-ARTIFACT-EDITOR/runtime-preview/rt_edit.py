"""Applies one exact replacement to the live file and the build copy: edit(path, old, new, count=1); DRY=1 only checks."""
import os,sys,glob
ROOT='/Users/ueli/Documents/semio'; COPY=ROOT+'/.cache/native-mcp/src'
T=glob.glob(ROOT+'/.🧬semio/🦑️repo/🎫️tickets/*26/*12/*22/COMPLETE-SEMIO-MCP*')[0]
def edit(path,old,new,count=1):
    done=[]
    for base in (ROOT,COPY):
        p=os.path.join(base,path); s=open(p,encoding='utf8').read()
        n=s.count(old)
        if s.count(new)>=count and (old in new or n==0): print('already',base==COPY,path); continue
        if n!=count: sys.exit(f'{n} matches (wanted {count}) in {p}: {old[:80]}')
        if not os.environ.get('DRY'): open(p,'w',encoding='utf8').write(s.replace(old,new))
        done.append(p)
    if not os.environ.get('DRY') and path not in open(T+'/kept-files.txt',encoding='utf8').read().split('\n'): open(T+'/kept-files.txt','a',encoding='utf8').write(path+'\n')
    print('edited',len(done),path)
