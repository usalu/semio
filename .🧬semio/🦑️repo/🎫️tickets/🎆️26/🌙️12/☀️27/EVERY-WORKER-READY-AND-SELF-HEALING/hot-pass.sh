#!/bin/zsh
# A quick second look at the folders of m08 in which something was written since 27 December: listing of only these, then the likely own edits that no copy has. Reads the worker only. Usage: hot-pass.sh <mark>
T="${0:A:h}"; cd /Users/ueli/Documents/semio || exit 2; S="$HOME/.local/share/semio"; x=$1; a="$S/m08-listing-$x"; o="$S/m08-unpublished-$x"; mkdir -p "$a" "$o"
python3 -I - "$x" <<'P'
import glob,json,os,sys,time
S=os.path.expanduser('~/.local/share/semio/');x=sys.argv[1];t=time.mktime((2026,12,27,0,0,0,0,0,-1))*1000;d=set();n=0
for f in glob.glob(S+'m08-listing-*/walk-whole.json'):
    if x in f: continue
    for p,(s,w) in json.load(open(f))['files'].items():
        if w>=t and '/' in p:
            q=p.rsplit('/',1)[0];d.add(q);n+=1
            while '/' in q: q=q.rsplit('/',1)[0];d.add(q)
json.dump({"dirs":['']+sorted(d),"files":{},"other":[],"errors":[],"left":{},"seeded":True},open(S+f'm08-listing-{x}/walk-whole.json','w'),ensure_ascii=False);print(n,'recent files in',len(d),'folders',flush=True)
json.dump(sorted(d),open(S+f'm08-hot-{x}.json','w'),ensure_ascii=False)
P
# only the hot folders and folders that are new: known quiet folders are not entered
python3 -I - "$x" <<'P'
import glob,json,os,subprocess,sys,time
S=os.path.expanduser('~/.local/share/semio/');x=sys.argv[1];A=S+f'm08-listing-{x}/walk-whole.json';s=json.load(open(A));known=set()
for f in glob.glob(S+'m08-listing-*/walk-whole.json'):
    if x in f: continue
    for p in json.load(open(f))['files']:
        while '/' in p:
            p=p.rsplit('/',1)[0]
            if p in known: break
            known.add(p)
skip={".git",".cache","node_modules","target","dist","📤️dist",".venv","__pycache__",".nx","🗑️generated","🗑generated","🤖️generated","🤖generated","⚡️cache"};todo=s['dirs'];F={};asked=set(todo);env={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off'}
while todo:
    c,todo=todo[:2000],todo[2000:]
    while [n for n in ('quiet','quiet-'+'g1-m08') if os.path.exists(os.path.expanduser('~/.local/share/semio/hub-slots/')+n)]: print('waits: quiet is set',flush=True);time.sleep(5)
    for _ in range(5):
        try:
            t=subprocess.run(['repo','fleet','mesh','call','g1-m08','listing','--input=-','--json','--language=en'],input=json.dumps({'dirs':c},ensure_ascii=False).encode(),capture_output=True,timeout=200,env=env).stdout.decode();R=json.JSONDecoder().raw_decode(t[t.index('{"'):])[0]['result'];break
        except Exception as e: print('again',type(e).__name__,flush=True);time.sleep(5)
    else: raise SystemExit('no answer')
    got=set()
    for r in R['rows']:
        got.add(r['dir'])
        for n,k,z,w in r.get('entries') or []:
            p=f"{r['dir']}/{n}" if r['dir'] else n
            if n in skip: continue
            if k=='f': F[p]=[z,w]
            elif k=='d' and p not in asked and p not in known: asked.add(p);todo.append(p)
    todo+=[q for q in c if q not in got];print(time.strftime('%H:%M:%S'),len(F),'files,',len(todo),'folders left',flush=True)
json.dump({"dirs":[],"files":F,"other":[],"errors":[],"left":{}},open(A,'w'),ensure_ascii=False)
P
python3 -I "$T/skip-known.py" m08 "$a/walk-whole.json" "$S/m08$x-fresh.json" && SINCE_MS=$(python3 -I -c "import time;print(int(time.mktime((2026,12,27,0,0,0,0,0,-1))*1000))") python3 -I "$T/likely-own.py" m08 m08-unpublished-likely-own-2026-12-29 "$S/m08$x-fresh.json" $x && python3 -I "$T/own-sent.py" m08 m08$x | head -5 || exit 1
python3 -I "$T/fast-save.py" m08 "m08-unpublished-$x" 2 "m08$x-likely-own.json"; python3 -I "$T/unsealed-export.py" m08 | head -1; echo "$(date +%T) m08 $x through"
