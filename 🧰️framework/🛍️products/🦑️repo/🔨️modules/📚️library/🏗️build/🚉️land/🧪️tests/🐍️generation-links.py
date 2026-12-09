import json,os,sys
root=sys.argv[1]
rows={}
for base,dirs,files in os.walk(root,followlinks=False):
    for name in dirs+files:
        path=os.path.join(base,name)
        if os.path.islink(path):rows[os.path.relpath(path,root)]=os.readlink(path)
print(json.dumps(rows,sort_keys=True))
