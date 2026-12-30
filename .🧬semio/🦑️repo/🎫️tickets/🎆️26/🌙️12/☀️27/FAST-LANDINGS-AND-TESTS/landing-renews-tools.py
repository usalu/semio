"""🔧 Says for each stage whether landing it makes every worker build its tools anew: only files that the sealed tools of this machine import count (tests and texts do not). Reads only.
Usage: python3 -I landing-renews-tools.py <stage>...   | exit 0 none renews the tools, 1 at least one does, 2 the tools could not be read"""
import glob,json,os,sys
B='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/⚡️cache/implementation/';H='/Users/ueli/.local/share/semio/';u=set();n=0
for f in glob.glob(B+'*/current.json'):
    with open(os.path.dirname(f)+'/'+json.load(open(f))['digest']+'.json',encoding='utf8') as h:u|={x['path'] for x in json.load(h)['files']};n+=1
if not sys.argv[1:] or n<9 or len(u)<4000:print(f'NOTHING CHECKED: only {n} entries, {len(u)} files read / NICHTS GEPRÜFT: nur {n} Einstiege, {len(u)} Dateien gelesen');sys.exit(2)
hit=False
for s in sys.argv[1:]:
    try:d=json.load(open(H+s+'/stage.json'));d['bases']
    except (OSError,ValueError,KeyError) as e:print(f'NOTHING CHECKED: {s} could not be read ({type(e).__name__}) / NICHTS GEPRÜFT: {s} nicht lesbar');sys.exit(2)
    paths=set(d['bases'])|set(d.get('deletes') or []);t=sorted(p for p in paths if p in u);code=[p for p in paths if d['bases'].get(p) is None and '🧪' not in p and p.endswith(('.ts','.mjs'))]
    hit|=bool(t);print(f'{s}: {len(paths)} files, {len(t)} in the tools:','renews the tools / erneuert die Werkzeuge' if t else 'renews nothing / erneuert nichts',f'({len(code)} new code files, count only when a tool file imports them)' if code else '');[print('   ',p[-110:]) for p in t[:5]]
sys.exit(1 if hit else 0)
