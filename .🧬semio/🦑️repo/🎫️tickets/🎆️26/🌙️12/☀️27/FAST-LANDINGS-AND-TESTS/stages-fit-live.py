"""🧷️ Says whether every base of my stages is still live's text, or the text of the stage named under it. Usage: python3 -I stages-fit-live.py [<stage>...]; `LIVE` when every file is live already; exit 1 when one moved."""
import hashlib,json,os,sys
H=os.path.expanduser('~/.local/share/semio/');R='/Users/ueli/Documents/semio/';sha=lambda q:hashlib.sha256(open(q,'rb').read()).hexdigest() if os.path.isfile(q) else None
bad=0
for s in sys.argv[1:] or ['producer-knows-the-fence-stage','refusal-names-its-cause-stage','workers-name-what-withholds-stage','stage-typecheck-on-workers-stage','a-run-that-ends-itself-is-not-finished-stage','crate-search-says-unknown-stage','copies-have-their-own-nx-folder-stage']:
    d=json.load(open(H+s+'/stage.json'));moved=[]
    for p,b in d['bases'].items():
        under=[H+a+'/tree/'+p for a in reversed(d.get('after') or []) if os.path.isfile(H+a+'/tree/'+p)]
        if sha(under[0] if under else R+p)!=b:moved.append(p)
    live=all(sha(R+p)==sha(H+s+'/tree/'+p) for p in d['bases'] if p not in (d.get('deletes') or [])) and not any(os.path.exists(R+p) for p in d.get('deletes') or [])
    if live:print('LIVE ',s,len(d['bases']));continue
    bad|=bool(moved);print('MOVED' if moved else 'fits ',s,len(d['bases']),*(m[-70:] for m in moved))
sys.exit(bad)
