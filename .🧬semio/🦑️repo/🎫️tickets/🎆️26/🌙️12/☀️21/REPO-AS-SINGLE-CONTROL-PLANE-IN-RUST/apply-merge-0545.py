import hashlib,json,os,shutil,sys
M,apply=sys.argv[1],'--apply' in sys.argv
digest=lambda path:hashlib.sha256(open(path,'rb').read()).hexdigest()[:16] if os.path.exists(path) else None
index=json.load(open(M+'/index.json'))
copies=[(M+'/out/'+row['n'],row['path'],row['live'],row['candidate']) for row in index['files']]
damaged=[source for source,_,_,candidate in copies if digest(source)!=candidate]
moved=[path for _,path,live,candidate in copies if digest(path) not in (live,candidate)]+[row['delete'] for row in index['delete'] if digest(row['delete']) not in (row['live'],None)]
print('copies',len(copies),'deletes',len(index['delete']),'damaged',damaged,'moved',moved)
if damaged or moved: sys.exit(1)
if apply:
    for source,path,_,_ in copies: shutil.copyfile(source,path)
    for row in index['delete']:
        if os.path.exists(row['delete']): os.remove(row['delete'])
    print('applied')
