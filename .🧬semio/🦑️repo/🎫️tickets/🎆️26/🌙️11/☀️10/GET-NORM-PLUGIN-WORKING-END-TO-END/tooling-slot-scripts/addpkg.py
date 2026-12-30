import json,os,subprocess,sys,glob
L='/Users/ueli/Documents/semio/node_modules';D='slot/node_modules';todo=list(sys.argv[1:]);done=set()
while todo:
    n=todo.pop()
    if n.startswith('@') and n.count('/')>1: n='/'.join(n.split('/')[:2])
    elif not n.startswith('@'): n=n.split('/')[0]
    s=os.path.join(L,n);d=os.path.join(D,n)
    if n in done or not os.path.isdir(s):continue
    done.add(n)
    if not os.path.exists(d):
        os.makedirs(os.path.dirname(d),exist_ok=True);subprocess.run(['cp','-cR',os.path.realpath(s),d],check=True)
    j=json.load(open(os.path.join(s,'package.json')));todo+=list(j.get('dependencies',{}))
print(len(done),'packages')
