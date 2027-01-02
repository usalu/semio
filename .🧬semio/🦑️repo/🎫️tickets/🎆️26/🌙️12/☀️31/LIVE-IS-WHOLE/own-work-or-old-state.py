"""🕰️ Of the texts that before-its-sync-goes-on.py counts as standing over another text: which stood in the repository's history once (an old state, nobody's unsent work) and which never did. Takes the secured copies' git sums and asks git only whether it knows them; opens no text for reading, changes nothing. Usage, from the checkout root: python3 -I own-work-or-old-state.py <folder of the counts>"""
import collections,glob,hashlib,os,subprocess,sys
S=os.path.expanduser('~/.local/share/semio/own-texts-secured/');I={}
for f in glob.glob(S+'g1-m*/*'):
    b=os.path.basename(f)
    if not f.endswith('.path'):I.setdefault((f.split('/')[-2],b[:64]),f)
def gid(f):d=open(f,'rb').read();return hashlib.sha1(b'blob %d\0'%len(d)+d).hexdigest()
for t in sorted(glob.glob(sys.argv[1]+'/g1-m*.tsv')):
    m=os.path.basename(t)[:-4];R=[l.rstrip('\n').split('\t') for l in open(t,encoding='utf8') if l.startswith('OVER ANOTHER TEXT')];G={}
    for c in R:
        f=I.get((m,c[4]))
        if f:G[c[3]]=gid(f)
    q=sorted(set(G.values()));a=subprocess.run(['git','cat-file','--batch-check'],input='\n'.join(q)+'\n',capture_output=True,text=True).stdout.split('\n') if q else [];known={x.split()[0] for x in a if ' blob ' in x};K=collections.Counter();O=[]
    for c in R:
        k='copy not found' if c[3] not in G else 'old state' if G[c[3]] in known else 'OWN WORK';K[c[1],k]+=1;O.append('\t'.join([k]+c[1:])+'\n')
    open(sys.argv[1]+'/'+m+'.own','w',encoding='utf8').write(''.join(sorted(O)))
    print(f"{m} | code: own work {K['code','OWN WORK']}, old state {K['code','old state']}, copy not found {K['code','copy not found']} | ticket: own work {K['ticket','OWN WORK']}, old state {K['ticket','old state']}, not found {K['ticket','copy not found']}",flush=True)
