import hashlib,json,os,sys
"""🌳️ Independent oracle: the digest of a folder as sorted (relative path, kind, content hash or link target) rows, read with the standard library only."""
def rows(root):
    out=[]
    for base,dirs,files in os.walk(root):
        for name in dirs+files:
            path=os.path.join(base,name);rel=os.path.relpath(path,root)
            if os.path.islink(path):out.append([rel,"link",os.readlink(path)])
            elif os.path.isdir(path):out.append([rel,"dir",""])
            else:out.append([rel,"file",hashlib.sha256(open(path,"rb").read()).hexdigest(),os.stat(path).st_mode & 0o777])
    return sorted(out)
print(json.dumps(rows(sys.argv[1])))
