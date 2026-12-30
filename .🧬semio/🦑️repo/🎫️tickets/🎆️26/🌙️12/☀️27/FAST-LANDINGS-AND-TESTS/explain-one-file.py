"""1️⃣ A machine that keeps ONE file in a version of its own: is every tool version of a reading the hub's record with only that file exchanged? Usage: python3 -I explain-one-file.py <reading.json> <path ending> <sha256 prefix of its own version>. Exit 0 all, 1 not all. Reads only."""
import glob,hashlib,json,os,re,sys,time
C='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/⚡️cache/implementation/';B='/Users/Shared/semio-store/v1/blobs/';v=json.load(open(sys.argv[1]));h=os.path.basename(glob.glob(B+sys.argv[3][:2]+'/'+sys.argv[3]+'*')[0]);z=os.path.getsize(B+h[:2]+'/'+h);bad=0
for n,r in sorted(v['entries'].items()):
    g=r['digest'];hit=None
    if g and os.path.isfile(C+n+'/'+g+'.json'):print(n[:8],g[:12],'known to the hub');continue
    for f in sorted((f for f in glob.glob(C+n+'/*.json') if re.fullmatch('[0-9a-f]{64}\\.json',os.path.basename(f))),key=os.path.getmtime,reverse=True):
        t=open(f,encoding='utf8').read();m=re.search(r'\{"path":"[^"]*'+re.escape(sys.argv[2])+r'","sha256":"([0-9a-f]{64})","size":(\d+)',t)
        if m and hashlib.sha256((t[:m.start(1)]+h+t[m.end(1):m.start(2)]+str(z)+t[m.end(2):]).encode()).hexdigest()==g:hit=f;break
    if hit is None:bad+=1
    print(n[:8],g[:12],'NOT EXPLAINED' if hit is None else f"= the hub's {os.path.basename(hit)[:12]} of {time.strftime('%T',time.localtime(os.path.getmtime(hit)))} with that one file",flush=True)
print(v['origin'],v['at'],'EXPLAINED' if not bad else f'{bad} NOT EXPLAINED');sys.exit(1 if bad else 0)
