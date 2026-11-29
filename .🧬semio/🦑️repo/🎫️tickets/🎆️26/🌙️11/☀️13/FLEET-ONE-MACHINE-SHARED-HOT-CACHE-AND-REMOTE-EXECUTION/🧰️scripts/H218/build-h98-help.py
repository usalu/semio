"""H218: adds the catalogue and help-snapshot part of stage-H98 on top of the H184 versions (run after build-h98.py)."""
import hashlib,json,os
SP='/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad'
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/'
B=SP+'/H218/stage-H98';sha=lambda b:hashlib.sha256(b).hexdigest()
OLDS='preflight [<path>...]';NEWS='preflight [<path|project[:target]>...]'
OLDE='; with paths, also run the limits check on them.';NEWE='; with paths, also run the limits check on them; with projects, the static build checks (generated files, imports, Cargo lock, sizes).'
OLDD='; mit Pfaden zusätzlich die Grenzprüfung auf ihnen.';NEWD='; mit Pfaden zusätzlich die Grenzprüfung auf ihnen; mit Projekten die statischen Build-Prüfungen (generierte Dateien, Importe, Cargo-Lock, Größen).'
def stage(rel,new):
    pred=open(f'{SP}/H184/stage-A/tree/{L}{rel}',encoding='utf8').read()
    os.makedirs(os.path.dirname(f'{B}/tree/{L}{rel}'),exist_ok=True)
    open(f'{B}/tree/{L}{rel}','w',encoding='utf8').write(new(pred))
    h=sha(pred.encode('utf8'));open(f'{B}/base/{h}','w',encoding='utf8').write(pred);return h
def catalog(t):
    assert t.count(OLDS)==1 and t.count(OLDE)==1 and t.count(OLDD)==1
    return t.replace(OLDS,NEWS).replace(OLDE,NEWE).replace(OLDD,NEWD)
def snapshots(t):
    d=json.loads(t);root=d['snapshots']
    for lang,old,new in(('en',OLDE,NEWE),('de',OLDD,NEWD)):
        rows=root[lang]['root'];i=next(i for i,x in enumerate(rows) if x.startswith('  '+OLDS))
        line=rows[i];rest=line[len('  '+OLDS):];column=len('  '+OLDS)+len(rest)-len(rest.lstrip(' '));summary=line[column:].replace(old,new)
        rows[i]=('  '+NEWS).ljust(column)+summary
        pre=root[lang]['preflight'];pre[0]=pre[0].replace(old,new);pre[3]=pre[3].replace(OLDS.split(' ',1)[1],NEWS.split(' ',1)[1])
    return json.dumps(d,ensure_ascii=False,indent=2)+'\n'
st=json.load(open(B+'/stage.json'))
st['bases'][L+'⚙️operations/🔣️catalog.json']=stage('⚙️operations/🔣️catalog.json',catalog)
st['bases'][L+'⚙️operations/🧪️tests/🧫️fixtures/📖️help/🔣️.json']=stage('⚙️operations/🧪️tests/🧫️fixtures/📖️help/🔣️.json',snapshots)
json.dump(st,open(B+'/stage.json','w'),ensure_ascii=False,indent=1)
