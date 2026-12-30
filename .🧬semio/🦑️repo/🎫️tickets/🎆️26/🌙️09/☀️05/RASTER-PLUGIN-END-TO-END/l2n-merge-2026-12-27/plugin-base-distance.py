import os,subprocess,collections,difflib
T='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END'
B=os.path.expanduser('~/.l/l2n'); R='/Users/ueli/Documents/semio'
L=[l.rstrip('\n').split('\t') for l in open(T+'/l2n-merge-2026-12-27/plugin.txt') if l[:5] in ('confl','clean')]
revs=['d9a463a0f42','a654c062bcc','fc3819f4fcd','efdf149e663','142d9e7a858','bcf017ebf0b','e44eaeaa8e4']
def show(rev,f):
    p=subprocess.run(['git','-C',R,'show',rev+':'+f],capture_output=True)
    return p.stdout.decode('utf-8','replace') if p.returncode==0 else None
def dist(x,y):
    a=collections.Counter(x.split('\n')); b=collections.Counter(y.split('\n'))
    return sum((a-b).values())+sum((b-a).values())
tot=collections.Counter()
print('class','785..; dist to result per rev [780,782,783,784,785,786,787,l2nbase]')
for c,f,*_ in L:
    b=B+'/result/'+f; a=B+'/base/'+f
    if not os.path.exists(a): continue
    res=open(b).read(); base=open(a).read()
    d=[]
    for r in revs:
        o=show(r,f); d.append(dist(o,res) if o is not None else -1)
    d.append(dist(base,res))
    print(c,d,f.split('🔨️modules/')[-1][-80:])
