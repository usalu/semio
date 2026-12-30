"""🧳️ Copies the set-aside texts of a machine that exist nowhere else to a folder of the hub, reading only, in small portions, and rests while the sync rounds of that machine are long. Every copy is checked by checksum when it arrives and again from disk at the end; a second start continues. Usage: lost-copy.py <machine> <history.tsv> <listing.json> <from HH:MM> <to HH:MM> <target folder>"""
import base64,hashlib,json,os,subprocess,sys,time
m,f,listing,lo,hi,out=sys.argv[1:];os.environ['SEMIO_REPO_SELF_REINSTALL']='off';A='/Users/Shared/semio-store/v1/origins/'+m+'/activity.json'
S=lambda b:hashlib.sha256(b).hexdigest();by={x['round']:x for x in json.load(open(listing))}
rows=[l.rstrip('\n').split('\t') for l in open(f)][1:];rows=[x for x in rows if x[0].startswith('NOWHERE') and lo<=x[2][7:12]<hi]
def place(x):return os.path.join(out,'tree',*x[7].split('/'))
def good(x):
    try:return S(open(place(x),'rb').read())==x[5]
    except OSError:return False
def turn():
    try:d=json.load(open(A));return max(d.get('turnMs') or 0,int(time.time()*1000)-(d.get('sinceMs') or 0) if d.get('stage') else 0) if False else d.get('turnMs') or 0
    except (OSError,ValueError):return 0
todo=[x for x in rows if not good(x)];bad=[];print(len(rows),'texts,',len(todo),'to copy',flush=True);worst=0;n=0
while todo:
    waited=0
    while turn()>150000:
        time.sleep(30);waited+=30
        if waited%300==0:print(time.strftime('%H:%M'),'resting, round of',turn()//1000,'s',flush=True)
        if waited>=5400:raise SystemExit('rounds stay long, stopped; start again to continue')
    part=[];size=0
    while todo and len(part)<100 and (not part or size+int(todo[0][4])<=1000000):x=todo.pop(0);part.append(x);size+=int(x[4])
    for attempt in range(3):
        try:
            o=subprocess.run(['repo','fleet','mesh','call',m,'lost','--json','--language=en','--input=-'],input=json.dumps({'op':'read','rounds':[x[6] for x in part]}),capture_output=True,text=True,errors='replace',cwd='/Users/ueli/Documents/semio',timeout=150);i=o.stdout.find('{"ok"');d=json.JSONDecoder().raw_decode(o.stdout[i:])[0] if i>=0 else {}
        except subprocess.TimeoutExpired:d={}
        if d.get('ok'):break
        print('no answer',str(d)[:200],flush=True);time.sleep(30)
    else:raise SystemExit('gave up; start again to continue')
    r=d['result'];got={g.get('round'):g for g in (r.get('rows') or r.get('rounds') or r.get('files') or []) if isinstance(g,dict)}
    for x in part:
        g=got.get(x[6]);b=None if g is None or not isinstance(g.get('base64'),str) else base64.b64decode(g['base64'])
        if b is None:
            if x[6] in (r.get('rest') or []):todo.append(x)
            else:bad.append((x[6],x[7],str((g or {}).get('error','not answered'))))
            continue
        if S(b)!=x[5]:bad.append((x[6],x[7],'other checksum'));continue
        p=place(x);os.makedirs(os.path.dirname(p),exist_ok=True);open(p,'wb').write(b)
    n+=1;t=turn();worst=max(worst,t)
    if n%5==0:print(time.strftime('%H:%M:%S'),'left',len(todo),'round',t//1000,'s, longest',worst//1000,'s, not copied',len(bad),flush=True)
    time.sleep(8)
ok=0
with open(os.path.join(out,'list.tsv'),'w') as w:
    w.write('path\tsha256\tbytes\tset aside (ms)\tset aside\tround on '+m+'\treplaced by the text of\tstamp of that text (ms)\tcopy\n')
    for x in rows:
        g=good(x);ok+=g;b=by[x[6]];w.write('\t'.join([x[7],x[5],x[4],str(int(b['writtenMs'])),x[2],x[6],str(b['origin']),str(b['eventMs']),'checked' if g else 'MISSING'])+'\n')
print('checked from disk',ok,'of',len(rows),'| longest round',worst//1000,'s');[print('NOT COPIED',*b) for b in bad]
