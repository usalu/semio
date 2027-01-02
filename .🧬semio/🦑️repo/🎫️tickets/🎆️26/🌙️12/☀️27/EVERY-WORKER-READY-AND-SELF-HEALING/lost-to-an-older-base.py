"""🧵️ For each case of `sent-over-newer.py` since a moment: which lines the replaced text had brought in (against its own base) and live lacks now. Reads journals, contents and live on the hub only. A line counts when it has more than three signs besides spaces. "Lacks" is no proof of a loss: an author may have removed it on purpose, and moved or rewritten lines count as lacking. Marked apart: the replaced text was the hub's landing of a file the sender itself began (its journal row is the first, or the hub's is and the sender's unsent copies hold the path). Usage: lost-to-an-older-base.py <"dd.mm.yyyy HH:MM"> <out.tsv>"""
import collections,glob,importlib.util,os,sys,time
s=importlib.util.spec_from_file_location("o",os.path.join(os.path.dirname(os.path.abspath(__file__)),"sent-over-newer.py"));o=importlib.util.module_from_spec(s);s.loader.exec_module(o)
LIVE="/Users/ueli/Documents/semio/";BLOBS="/Users/Shared/semio-store/v1/blobs/"
def lines(x):
    """📃️ The telling lines of a content, or None when it is not there or no text."""
    if x is None:return collections.Counter()
    try:return collections.Counter(l.strip() for l in open(f"{BLOBS}{x[:2]}/{x}",encoding="utf8").read().split("\n") if len(l.strip())>3)
    except (OSError,UnicodeDecodeError):return None
at={};rows=o.take(at);own={(w,p) for h,p,x,b,w in rows}|{(os.path.basename(f)[:-4],l.split("\t")[0]) for f in glob.glob(os.path.expanduser("~/.local/share/semio/own-texts-record/g1-m??.tsv")) for l in open(f,encoding="utf8")};first={}
for h,p,x,b,w in rows:first.setdefault(p,w)
base={(h,p):b for h,p,_,b,_ in rows};C=o.judge(rows,{},time.mktime(time.strptime(sys.argv[1],"%d.%m.%Y %H:%M"))*1000);S=collections.Counter();out=[]
for h,who,p,x,b,k in C:
    v=lines(k[1]);w=lines(base.get((k[0],p)))
    try:n=collections.Counter(l.strip() for l in open(LIVE+p,encoding="utf8").read().split("\n"))
    except (OSError,UnicodeDecodeError):n=None
    if k[1] is None:r="was a deletion"
    elif v is None or w is None:r="cannot be compared"
    elif n is None:r="not on live any more"
    else:
        add=v-w;miss=add-n;r="nothing lacking" if not miss else f"{sum(miss.values())} of {sum(add.values())} lines lacking"
    if k[2]=="g1-server" and (first.get(p)==who or first.get(p)=="g1-server" and (who,p) in own) and "lacking" in r and r[0].isdigit():r="its own file, landed by the hub: "+r
    S[who,"lacking" if "lacking" in r and r[0].isdigit() else r]+=1;out.append("\t".join([time.strftime("%d.%m. %T",time.localtime(int(h[:13])/1000)),who,k[2],str(x),str(b),str(k[1]),r,p]))
open(sys.argv[2],"w",encoding="utf8").write("\n".join(out)+"\n");print(len(C),"cases,",len({c[2] for c in C}),"files");[print(*k,v) for k,v in sorted(S.items())]
