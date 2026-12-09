import json,os,sys
root=sys.argv[1];excluded=set(json.loads(sys.argv[2]));rows=[]
for directory,dirs,files in os.walk(root,followlinks=False):
    for name in list(dirs):
        path=os.path.join(directory,name)
        if name in excluded:dirs.remove(name)
        elif os.path.islink(path):rows.append(os.path.relpath(path,root).replace(os.sep,"/"));dirs.remove(name)
    rows.extend(os.path.relpath(os.path.join(directory,name),root).replace(os.sep,"/") for name in files if name not in excluded)
print(json.dumps(sorted(rows)))
