"""🧷️ Whether every sealed command of the hub holds live's text in all its files, and the cache server is in no handover. Reads only. Exit 0: settled; 1: not. Prints one line per command that is behind."""
import glob,hashlib,json,os,re,sys,time
R='/Users/ueli/Documents/semio/';S=os.path.join(R,json.load(open(R+'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔣️.json'))['cacheDirectory']);seen={}
def live(p):
    if p not in seen:
        try:
            with open(R+p,'rb') as f:seen[p]=hashlib.sha256(f.read()).hexdigest()
        except OSError:seen[p]=None
    return seen[p]
bad=n=0
for c in sorted(glob.glob(S+'/*/current.json')):
    d=json.load(open(c));f=os.path.join(os.path.dirname(c),d['digest']+'.json')
    if '🚪️entry' in d['entry']:continue
    n+=1;old=[x['path'] for x in json.load(open(f))['files'] if live(x['path'])!=x['sha256']]
    if old:bad+=1;print('behind',time.strftime('%H:%M:%S',time.localtime(d['promotedAtMs']/1000)),d['entry'].split('⌨️command/')[-1],len(old),[p[-60:] for p in old[:3]])
rows=[l for l in open(R+'.cache/f/sidecars/build-cache.log',encoding='utf8',errors='replace').read()[-400000:].split('\n') if 'cache handover' in l]
moving=bool(rows) and 'listens' not in rows[-1]
print('commands',n,'behind',bad,'| handover going on' if moving else '| cache server settled');sys.exit(1 if bad or moving else 0)
