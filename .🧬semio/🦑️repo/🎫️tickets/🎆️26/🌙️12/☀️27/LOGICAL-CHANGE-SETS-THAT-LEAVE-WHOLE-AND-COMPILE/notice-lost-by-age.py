"""notice-lost-by-age.py: keeps base, lost version and replacing save of the five open cases and tells the authors, once per machine."""
import glob,hashlib,json,os,shutil,subprocess,sys
os.chdir("/Users/ueli/Documents/semio");H=os.path.expanduser("~/.local/share/semio/lost-by-age-2026-12-28/");B="/Users/Shared/semio-store/v1/blobs/"
T=os.path.dirname(os.path.abspath(__file__))+"/fleet-agents.ts"
listed=[line for line in open(os.path.expanduser("~/.local/share/semio/released-saves-conflicts-2026-12-28/list.txt"),encoding="utf8") if "conflicts" in line]
doc=open(os.path.dirname(os.path.abspath(__file__))+"/lost-by-age-conflicts.md",encoding="utf8").read()
rows=[[c.strip() for c in l.strip().strip("|").split("|")] for l in doc.split("\n") if l.startswith("| ") and l[2:3].isdigit()][:5]
send={}
for row in rows:
    path,author,verdict,why=row[1].strip("`"),"g1-"+row[2].split(",")[0],row[-2],row[-1]
    line=[l for l in listed if l.strip().endswith(path)];assert len(line)==1,(path,len(line))
    w=line[0].split();save,head,base=w[w.index("save")+1],w[w.index("over")+1].strip(","),w[w.index("base")+1].strip(":")
    folder=H+row[0]+"/";os.makedirs(folder,exist_ok=True);open(folder+"path.txt","w").write(path+"\n")
    for name,sha in (("base",base),("yours",head),("replaced-by",save)):
        found=glob.glob(f"{B}{sha[:2]}/{sha}*");assert len(found)==1,(sha,found);shutil.copyfile(found[0],folder+name)
    send.setdefault(author,[]).append((row[0],path,head,save,verdict))
for machine,cases in send.items():
    lines="\n".join(f"- {path}\n  yours {head}, replaced by {save}; copies: {H.replace(os.path.expanduser('~'),'~')}{number}/ (base, yours, replaced-by)" for number,path,head,save,_ in cases)
    en=f"A change of yours was taken out of the shared text by the file sync, not by a person: an older save that had been held was applied by itself after six hours. It is not in the shared file today, and we cannot tell whether it is still wanted:\n{lines}\nPlease look whether something of yours is missing and put it back if so. We have changed nothing there. The copies lie on the hub (g1-server)."
    de=f"Eine Änderung von dir hat der Dateiabgleich aus dem gemeinsamen Text genommen, kein Mensch: Eine ältere, zurückgehaltene Speicherung wurde nach sechs Stunden von selbst angewendet. Sie steht heute nicht in der gemeinsamen Datei, und wir können nicht erkennen, ob sie noch gewollt ist:\n{lines}\nBitte sieh nach, ob dir etwas fehlt, und trage es dann wieder ein. Wir haben dort nichts geändert. Die Kopien liegen auf dem Hub (g1-server)."
    print(machine,[(n,v,p[-60:]) for n,p,_,_,v in cases])
    if "--send" in sys.argv:
        r=subprocess.run([os.path.expanduser("~/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"),T,"send","--to="+machine,"--notice="+hashlib.sha256(("lost-by-age-2026-12-28-"+machine).encode()).hexdigest()[:16],"--en="+en,"--de="+de],capture_output=True,text=True,timeout=60,env={**os.environ,"SEMIO_LANGUAGE":"en"});print("  ",r.returncode,(r.stdout+r.stderr).strip()[-120:])
