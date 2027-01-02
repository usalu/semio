"""🧮️ Counts, every minute, what one Mac puts over newer texts of others since a moment, with `lost-to-an-older-base.py`. Ends at <most> cases, at the first file of weight where lines are gone (root manifests and locks, the repo tools, the kernel, the store), or after <minutes>. Last line: cases, cases with lines lacking, rows sent. Usage: wave-count.py <g1-m15> <"dd.mm.yyyy HH:MM"> <most> <minutes> <out.tsv>"""
import glob,json,os,re,subprocess,sys,time
m,since,most,minutes,out=sys.argv[1],sys.argv[2],int(sys.argv[3]),float(sys.argv[4]),sys.argv[5];H=os.path.dirname(os.path.abspath(__file__));end=time.time()+minutes*60;a=time.mktime(time.strptime(since,"%d.%m.%Y %H:%M"))
W=re.compile(r"^(Cargo\.(toml|lock)|bun\.lock|package\.json|nx\.json|tsconfig[^/]*\.json)$|🛍️products/🦑️repo/|/🧿️kernel/|/🏪️store/|/🗄️store/")
while True:
    subprocess.run([sys.executable,"-B",H+"/lost-to-an-older-base.py",since,out],capture_output=True);R=[l.rstrip("\n").split("\t") for l in open(out,encoding="utf8") if l.strip()] if os.path.exists(out) else [];R=[c for c in R if c[1]==m];lack=[c for c in R if c[6][:1].isdigit() or "lines lacking" in c[6]];gained=[c for c in R if W.search(c[7]) and c not in lack];heavy=[c for c in lack if W.search(c[7])]
    if heavy or len(R)>=most or time.time()>end:break
    time.sleep(60)
n=0
for f in glob.glob(f"/Users/Shared/semio-store/v1/origins/{m}/segments/*.jsonl"):
    if "/._" in f:continue
    for l in open(f,errors="replace"):
        try:d=json.loads(l)
        except ValueError:continue
        n+="path" in d and int(d["hlc"][:13])/1000>=a
print(time.strftime("%T"),m,"cases",len(R),"| with lines lacking",len(lack),"| of weight with lines gone",len(heavy),"| of weight, only gained",[c[7][-70:] for c in gained],"| rows sent",n)
for c in heavy[:5]+lack[:25]:print("  ",c[0],"over",c[2],"|",c[6],"|",c[7][-130:])
