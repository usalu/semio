"""🗄️ Secures the waiting texts of g1-m03 from the store: its sync copied each waiting file into the blobs in every round, so no contact with the machine is needed for them. For every row of the list (path, checksum, time) it says whether live holds the same text, whether any journal names the checksum, and whether the blob is here; blobs of texts that are neither on live nor in a journal are copied into own-texts-secured/g1-m03 with their paths beside them. Reads the store and live, writes only the secured copies and the table.
usage: nice -n 19 python3 -I g1-m03-from-store.py <list.tsv> <out.tsv>"""
import glob,hashlib,json,os,shutil,sys,time

live=os.path.dirname(os.path.abspath(__file__)).split(".🧬semio/")[0];store="/Users/Shared/semio-store/v1/";held=os.path.expanduser("~/.local/share/semio/own-texts-secured/g1-m03/");os.makedirs(held,exist_ok=True,mode=0o700)
rows=[line.rstrip("\n").split("\t") for line in open(sys.argv[1],encoding="utf8") if line.strip()];wanted={row[1] for row in rows};named={}
for segment in sorted(glob.glob(store+"origins/*/segments/*.jsonl")):
    origin=segment.split("/")[-3]
    with open(segment,encoding="utf8",errors="replace") as lines:
        for line in lines:
            at=line.find('"sha256":"')
            if at<0:continue
            sha=line[at+10:at+74]
            if sha in wanted:named.setdefault(sha,set()).add(origin)
print(time.strftime("%T"),"journals read,",len(named),"of",len(wanted),"checksums named",flush=True)
def of_live(path):
    try:
        with open(live+path,"rb") as handle:return hashlib.sha256(handle.read()).hexdigest()
    except OSError:return None
paths={};out=[];counts={}
for path,sha,when in rows:
    now=of_live(path);blob=store+"blobs/"+sha[:2]+"/"+sha
    if now==sha:state="on live"
    elif sha in named:state="in a journal"
    elif os.path.isfile(blob):state="secured from the store";paths.setdefault(sha,[]).append(path)
    else:state="fetch from the machine"
    counts[state]=counts.get(state,0)+1;out.append((path,sha,when,state,"missing on live" if now is None else "live differs" if now!=sha else "same"))
copied=0;broken=[];size=0
for sha,names in paths.items():
    blob=store+"blobs/"+sha[:2]+"/"+sha
    if not os.path.isfile(held+sha):
        data=open(blob,"rb").read()
        if hashlib.sha256(data).hexdigest()!=sha:broken.append(sha);continue
        open(held+sha,"wb").write(data);copied+=1;size+=len(data)
    known=open(held+sha+".path",encoding="utf8").read().split("\n") if os.path.isfile(held+sha+".path") else []
    open(held+sha+".path","w",encoding="utf8").write("\n".join(dict.fromkeys([*[k for k in known if k],*names])))
open(sys.argv[2],"w",encoding="utf8").write("".join("\t".join(row)+"\n" for row in out))
print(time.strftime("%T"),"rows",len(rows),counts,"distinct texts held",len(paths),"newly copied",copied,size>>10,"KiB, blob does not fit its name",len(broken))
