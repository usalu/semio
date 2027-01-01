"""🗝️ Lays hub-list-and-lock-whole-stage: the hub's good list f2855a86 over an old one that names crates live does not have, and the lock exactly as Cargo writes it for live of this minute, so that real changes that came with the old list's lock stay. Refuses when live's list holds any line but the old one's known ones, when a package of live's lock besides the four dead ones would go, or when Cargo wants something from outside. Lands nothing. Usage, from the checkout root: python3 -I lay-good-hub-list.py [--with=<stage laid beside it only for the question>]"""
import glob,hashlib,json,os,shutil,subprocess,sys,time
B="/Users/Shared/semio-store/v1/blobs/";A="/private/tmp/claude-501/s/660433929186/scratchpad/";S=os.path.expanduser("~/.local/share/semio/hub-list-and-lock-whole-stage/");L,K="🌎️hub/Cargo.toml","🌎️hub/Cargo.lock";rd=lambda p:open(p,encoding="utf8",newline="").read();h=lambda t:hashlib.sha256(t.encode()).hexdigest()
good=rd(glob.glob(B+"f2/f2855a86*")[0]);now=rd(L)
if now==good:sys.exit("the good list is on live already")
dead=[l for l in now.split("\n") if "🗃️apps/🌍️en1997" in l or "🗃️apps/🫨️en1998" in l];extra=set(now.split("\n"))-set(good.split("\n"))-set(dead);gone=set(good.split("\n"))-set(now.split("\n"))
if extra or gone:sys.exit(f"live's list has more than the old one: {sorted(extra)[:5]} gone {sorted(gone)[:5]}")
def lay(lock):
    shutil.rmtree(S,ignore_errors=True);os.makedirs(S+"tree/🌎️hub");open(S+"tree/"+L,"w",encoding="utf8",newline="").write(good);B={L:h(now)}
    if lock:open(S+"tree/"+K,"w",encoding="utf8",newline="").write(lock);B[K]=h(rd(K))
    json.dump({"version":1,"id":"hub-list-and-lock-whole","lane":"agent","title":"The hub loads again: the good list back over the old one, which names four crates live does not have; the lock as Cargo writes it for live now","after":[],"deletes":[],"bases":B},open(S+"stage.json","w"),ensure_ascii=False)
W=next((a[7:] for a in sys.argv if a.startswith("--with=")),None);Q="hub-list-question-CHECK-ONLY-stage"
def ask():
    q=os.path.dirname(S.rstrip("/"))+"/"+Q;shutil.rmtree(q,ignore_errors=True);shutil.copytree(S.rstrip("/"),q);W and shutil.copytree(os.path.dirname(S.rstrip("/"))+"/"+W+"/tree",q+"/tree",dirs_exist_ok=True)
    if W:j=json.load(open(q+"/stage.json"));j["bases"].update(json.load(open(os.path.dirname(S.rstrip("/"))+"/"+W+"/stage.json"))["bases"]);json.dump(j,open(q+"/stage.json","w"),ensure_ascii=False)
    o=subprocess.run([sys.executable,"-I",A+"ask.py",Q,"🌎️hub"],capture_output=True,text=True);print(time.strftime("%T"),o.stdout.split("\n")[0][:260],o.stderr[-200:]);return o.stdout
lay(None);o=ask()
if "fits" not in o:sys.exit("Cargo refuses")
new=rd(A+"lock-🌎️hub") if "NEW TEXT" in o else rd(K);n=lambda t:{b.split('"')[1]+" "+b.split('"')[3]:b for b in t.split("[[package]]\n")[1:]};a,b=n(rd(K)),n(new);went=sorted(set(a)-set(b));print("packages gone",went,"come",sorted(set(b)-set(a)),"other dependencies",[k for k in a if k in b and a[k]!=b[k]])
if [w for w in went if "-en1997-" not in w and "-en1998-" not in w]:sys.exit("more than the dead ones would go")
lay(new);o=ask();print("CARGO = STAGE" if rd(A+"lock-🌎️hub")==new else "ANOTHER TEXT")
