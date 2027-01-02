#!/usr/bin/env python3
"""🔏️ compile-proof.py <stage>... | test: whether a stage with a `.rs`, `Cargo.toml` or `Cargo.lock` has a proof of its compile, written by remote-exec's run itself into ~/.local/share/semio/compile-proofs.jsonl and never by a session (coordinating session, 2 January 2027, 10:20). A proof counts when its `sum` is the stage's present one, its exit is 0, no crate is red, every crate directly above has finished, its log still has the sum it names and ends the way the line says, and it has not grown old: each file of `own` stands on live (or in the stage) as it was carried. A file below that has moved is named, and ends the proof when it is Rust or a manifest that the run mounted. Prints one line a stage: `proof: yes`, `proof: not needed`, or `would be refused: <why>`. Exit 1 when one would be refused.
On 2 January it only speaks; from the evening of 3 January it decides, by the coordinating session's word. An emergency goes by its own hand, per sum, as a line `no-proof <sum> <why>` in its approved.txt.
@see approved.py"""
import hashlib,json,os,re,subprocess,sys
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");T=os.path.dirname(os.path.abspath(__file__))+"/";P=S+"compile-proofs.jsonl";A="/private/tmp/claude-501/s/858292170692/scratchpad/approved.txt"
rust=lambda p:p.endswith((".rs","/Cargo.toml","/Cargo.lock")) or p in("Cargo.toml","Cargo.lock")
sha=lambda f:hashlib.sha256(open(f,"rb").read()).hexdigest() if os.path.isfile(f) else None
def lines(text):
    """📖️ The proofs of the file; a torn line is no proof."""
    for l in text.split("\n"):
        try:d=json.loads(l)
        except ValueError:continue
        if isinstance(d,dict) and d.get("version")==1:yield d
def table(path):
    """🧾️ path → sum, of a JSON object or of a list of {path, sha256}."""
    d=json.load(open(path,encoding="utf8"));return dict(d) if isinstance(d,dict) else {r["path"]:r["sha256"] for r in d}
def flaw(d,sum_,now,read=table,log=sha):
    """🔎️ Why this line is no proof for a stage with this sum, or None. `now` gives the text a path has with the stage over live, as its sum."""
    if d.get("sum")!=sum_:return "another sum"
    if d.get("exit")!=0:return f"the run ended with {d.get('exit')}"
    if d.get("red"):return "red: "+", ".join(map(str,d["red"][:3]))
    if not d.get("crates"):return "it names no crate"
    open_=[a.get("crate") for a in d.get("above") or [] if not a.get("finished")]
    if d.get("above") is None:return "it does not say what stands directly above"
    if open_:return "not finished above: "+", ".join(map(str,open_[:3]))
    if log(d.get("log") or "")!=d.get("logSha256") or not d.get("logSha256"):return "its log is gone or another one"
    try:sent=read(d["manifest"]);own=read(d["own"]) if str(d.get("own","")).endswith(".json") else {p:sent[p] for p in d["own"]}
    except(OSError,ValueError,KeyError,TypeError):return "its list of files cannot be read"
    moved=[p for p in own if now(p)!=sent.get(p)]
    if moved:return f"grown old, {len(moved)} of its own files have changed: "+moved[0][-90:]
    below=[p for p in sent if p not in own and now(p)!=sent[p] and rust(p)]
    return f"grown old, {len(below)} Rust files or manifests below have changed: "+below[0][-90:] if below else None
def judge(stage,proofs,word):
    d=json.load(open(S+stage+"/stage.json",encoding="utf8"));touched=[p for p in set(d["bases"])|set(d.get("deletes") or []) if rust(p)]
    if not touched:return 0,"proof: not needed, no Rust and no manifest"
    x=subprocess.run([sys.executable,"-I",T+"stage-sum.py",stage],capture_output=True,text=True).stdout.split(" ")[0]
    if re.search(r"^no-proof "+x+r" \S",word,re.M):return 0,"proof: none, by the coordinating session's own hand for this sum"
    gone=set(d.get("deletes") or []);seen={}
    def now(p):
        if p not in seen:seen[p]=None if p in gone else sha(S+stage+"/tree/"+p) if p in d["bases"] else sha(L+p)
        return seen[p]
    mine=[q for q in proofs if q.get("stage")==stage or q.get("sum")==x];why="no compile of it is on record"
    for q in reversed(mine):
        f=flaw(q,x,now)
        if f is None:return 0,f"proof: yes, {q.get('command')} on {q.get('worker')}, {len(q['crates'])} crates and {len(q['above'])} above"
        if why.startswith("no compile") or why=="another sum":why=f
    return 1,"would be refused: "+why+f" ({len(touched)} Rust files or manifests)"
def test():
    sent={"a/x.rs":"1","b/y.rs":"2","c/d.json":"3"};q={"version":1,"sum":"s","exit":0,"red":[],"crates":["a"],"above":[{"crate":"u","finished":True}],"log":"l","logSha256":"L","manifest":"m","own":["a/x.rs"]};now=sent.get;r=lambda p:sent;g=lambda f:"L"
    assert flaw(q,"s",now,r,g) is None and flaw(q,"t",now,r,g)=="another sum" and "ended with 101" in flaw({**q,"exit":101},"s",now,r,g) and "red" in flaw({**q,"red":["a"]},"s",now,r,g)
    assert "above: u" in flaw({**q,"above":[{"crate":"u","finished":False}]},"s",now,r,g) and "directly above" in flaw({**q,"above":None},"s",now,r,g) and "log" in flaw(q,"s",now,r,lambda f:"Z") and "log" in flaw({**q,"logSha256":None},"s",now,r,lambda f:None)
    assert "its own files" in flaw(q,"s",{**sent,"a/x.rs":"9"}.get,r,g) and "below" in flaw(q,"s",{**sent,"b/y.rs":"9"}.get,r,g) and flaw(q,"s",{**sent,"c/d.json":"9"}.get,r,g) is None
    assert "cannot be read" in flaw({**q,"own":["z"]},"s",now,r,g) and [d["a"] for d in lines('{"version":1,"a":2}\n{"vers\n{"version":2,"a":3}')]==[2] and rust("a/Cargo.lock") and rust("Cargo.toml") and not rust("a/b.ts");print("all good")
def main(stages):
    proofs=list(lines(open(P,encoding="utf8").read())) if os.path.isfile(P) else [];word=open(A,encoding="utf8").read() if os.path.isfile(A) else "";bad=0
    for s in stages:c,t=judge(s,proofs,word);bad|=c;print(s,"|",t)
    return bad
if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["test"] else main(sys.argv[1:]) if sys.argv[1:] else __doc__)
