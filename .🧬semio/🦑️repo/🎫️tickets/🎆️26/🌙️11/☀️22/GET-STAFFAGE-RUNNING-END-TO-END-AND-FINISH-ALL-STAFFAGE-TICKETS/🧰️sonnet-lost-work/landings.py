import glob,hashlib,os,subprocess,sys,json
R='/Users/ueli/Documents/semio'
T=sys.argv[1]
C='🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/'
sha=lambda p: hashlib.sha256(open(p,'rb').read()).hexdigest()[:8] if os.path.exists(p) else '-'
def head(p):
    r=subprocess.run(['git','cat-file','blob','HEAD:'+p],cwd=R,capture_output=True)
    return hashlib.sha256(r.stdout).hexdigest()[:8] if r.returncode==0 else '-'
lost={}
for p in glob.glob(R+'/.cache/f/lost/*/'+C+'*/*/🔣️.json'):
    k=p.split(C)[1]; 
    if k not in lost or os.path.getmtime(p)>os.path.getmtime(lost[k]): lost[k]=p
for lane in sorted(glob.glob(f'{R}/{T}/🧰️fable-*')):
    for lp in sorted(glob.glob(lane+'/landing/*/*/🔣️.json')+glob.glob(lane+'/landing/*/*/*/🔣️.json')):
        k=lp.split('/landing/')[1]
        bp=lane+'/before/'+k
        print(os.path.basename(lane)[8:],k.split('/🔣️')[0],'before',sha(bp),'landing',sha(lp),'live',sha(R+'/'+C+k),'HEAD',head(C+k),'lost',sha(lost[k]) if k in lost else '-')
