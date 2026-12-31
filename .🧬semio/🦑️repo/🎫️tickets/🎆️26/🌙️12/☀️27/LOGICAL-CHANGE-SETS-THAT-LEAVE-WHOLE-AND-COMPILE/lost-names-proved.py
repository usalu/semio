"""🧪️ Lets Bun's bundler resolve every importer of lost-names.tsv on live, one at a time and under no-write-to-live.sh: only what it calls "No matching export" or cannot resolve counts. Types leave no trace there, so rows of kind `no type` are left out. Writes lost-names-proved.tsv. Usage: python3 -I lost-names-proved.py <scratch folder>"""
import csv,os,re,subprocess,sys
C=os.path.dirname(os.path.abspath(__file__))+"/";R="/Users/ueli/Documents/semio";B=os.path.expanduser("~/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun");rows=list(csv.reader(open(C+"lost-names.tsv",encoding="utf8"),delimiter="\t",quoting=csv.QUOTE_NONE))[1:];out={}
for x in rows:
    if x[2]=="no type":continue
    for i in x[6].split("; "):
        r=subprocess.run([C+"../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/no-write-to-live.sh",B,"build","--target=bun","--packages=external","--outdir="+sys.argv[1]+"/out","./"+i],cwd=R,capture_output=True,text=True,timeout=90,env={**os.environ,"TMPDIR":sys.argv[1],"BUN_RUNTIME_TRANSPILER_CACHE_PATH":"0"});e=r.stdout+r.stderr
        for f,n in re.findall(r'No matching export in "([^"]+)" for import "([^"]+)"',e):out.setdefault((f,"no name"),{}).setdefault(n,set()).add(i)
        for n in re.findall(r'Could not resolve: "(\.[^"]+)"',e):out.setdefault((n,"no file"),{}).setdefault("",set()).add(i)
have={x[4]:x[5] for x in rows}
with open(C+"lost-names-proved.tsv","w",encoding="utf8") as h:
    print("kind","file on live","names it lacks","m03 has the file's names","lost change","importers",sep="\t",file=h)
    for (f,k),N in sorted(out.items()):I=sorted({i for s in N.values() for i in s});print(k,f,", ".join(sorted(N)),"yes" if f in have else "not compared",have.get(f,""),"; ".join(I),sep="\t",file=h);print(k,"|",", ".join(sorted(N))[:130],"|","/".join(f.split("/")[-4:]),"|",have.get(f,"other"),"|",len(I),"importers, no test:",[i[-60:] for i in I if "🧪️" not in i])
