import subprocess,os,sys,hashlib,json
R='/Users/ueli/Documents/semio'; C='/Users/ueli/.l/3f08/c/6eded833ff20'
roots=['✏️s','♻️mit-bestand']
def blob(b): return hashlib.sha1(b'blob %d\0'%len(b)+b).hexdigest()
def h(p):
    try:
        with open(p,'rb') as f: return blob(f.read())
    except (FileNotFoundError,IsADirectoryError,NotADirectoryError): return None
out=subprocess.run(['git','-C',R,'ls-tree','-r','-z','HEAD','--']+roots,capture_output=True).stdout
res={k:[] for k in ['same','live_missing_cut_eq','live_missing_cut_diff','lost_edit','live_newer_keep','conflict_3way','cut_missing_live_eq']}
for ent in out.split(b'\0'):
    if not ent: continue
    meta,path=ent.split(b'\t',1); mode,typ,oid=meta.split(b' ')
    if mode==b'160000' or mode==b'120000': continue
    oid=oid.decode(); live=h(os.path.join(R.encode(),path)); cut=h(os.path.join(C.encode(),path))
    if live is None:
        k='live_missing_cut_diff' if cut not in (None,oid) else 'live_missing_cut_eq'
    elif live==oid:
        k='lost_edit' if cut not in (None,oid) else 'same'
    else:
        k='conflict_3way' if cut not in (None,oid) and live!=cut else 'live_newer_keep'
        if k=='conflict_3way' and False: pass
    res[k].append((path.decode('utf8','surrogateescape'),oid))
for k,v in res.items(): print(k,len(v))
pdf='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf'
print('pdf missing',sum(1 for k in('live_missing_cut_eq','live_missing_cut_diff') for p,_ in res[k] if p.startswith(pdf)))
json.dump(res,open(sys.argv[1],'w'))
