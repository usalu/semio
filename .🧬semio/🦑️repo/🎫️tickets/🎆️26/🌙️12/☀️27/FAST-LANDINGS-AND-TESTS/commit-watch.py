#!/usr/bin/env python3
"""🖊️ commit-watch.py <hours> | look | test: somebody commits on the hub itself: no landing while it lasts, since each one changes files under their hands (coordinating session, 1 January 2027, 13:18). Looks every 15 seconds for a git that writes: `commit`, `commit-tree`, `add`, `stage` or `update-index` in this checkout (not `write-tree`: GitKraken runs it by itself whenever it refreshes, five times on 1 January 2027 without a commit), or an index lock older than 10 seconds. While it is so, and two minutes longer, `hold-landings-until` names a time five minutes ahead, which every last look and landing asks; a hold that somebody else has written is left as it is. Writes one line when it begins and one when it ends into 🗑️generated/commit-watch.log. Touches nothing of `.git`.
@see clear-new-files.py, before-go.py"""
import os,re,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));L=os.path.expanduser("~/Documents/semio");H=os.path.expanduser("~/.local/share/semio/hold-landings-until");OURS="commit-watch.py"
def writes(lines,root=L):
    """🔎️ The git commands among these `folder? command` lines that write a commit or the index."""
    out=[]
    for l in lines:
        m=re.search(r"(?:^|/)git((?:\s+(?:-c\s+\S+|-C\s+\S+|--[\w-]+(?:=\S+)?))*)\s+(commit-tree|commit|add|stage|apply|update-index)\b(.*)$",l)
        if m and not re.search(r"--dry-run|--refresh\b",m[3]) and not re.search(r"-C\s+(?!"+re.escape(root)+r"(?:\s|$))\S+",m[1]):out.append(m[2])
    return out
def locked(now=None,path=L+"/.git/index.lock"):
    try:return (now or time.time())-os.stat(path).st_mtime>10
    except OSError:return False
def look():
    p=subprocess.run(["ps","-axww","-o","command="],capture_output=True,text=True,errors="replace").stdout.split("\n");w=writes(p);return sorted(set(w))+(["index.lock"] if locked() else [])
def hold(now,path=H):
    """⏳️ Writes our own hold, or prolongs it; never over another one's that still holds."""
    try:t=open(path,encoding="utf8").read()
    except OSError:t=""
    if t.strip() and OURS not in t and t.strip()[:16]>time.strftime("%Y-%m-%d %H:%M",time.localtime(now)):return False
    open(path+".n","w",encoding="utf8").write(time.strftime("%Y-%m-%d %H:%M",time.localtime(now+300))+" # "+OURS+": somebody commits on the hub\n");os.replace(path+".n",path);return True
def clear(path=H):
    try:
        if OURS in open(path,encoding="utf8").read():os.remove(path)
    except OSError:pass
def say(l):
    with open(T+"/🗑️generated/commit-watch.log","a",encoding="utf8") as o:o.write(time.strftime("%Y-%m-%d %H:%M:%S ")+l+"\n")
def main(hours):
    end=time.time()+3600*hours;since=last=None
    while time.time()<end:
        w=look();now=time.time()
        if w:
            if since is None:since=now;say("BEGINS | "+", ".join(w))
            last=now
        if since is not None:
            if now-last<120:hold(now)
            else:clear();say(f"ENDS | after {(last-since)/60:.0f} min");since=None
        time.sleep(15)
    clear()
def test():
    import tempfile
    assert writes(["/opt/homebrew/bin/git -c gpg.format=ssh -c commit.gpgSign=1 -c fetch.prune=1 commit -m x","git -c a=b status --porcelain","git --no-optional-locks diff commit","git -C /other commit -m y","git -C "+L+" write-tree","git add -A --dry-run","GitKraken commit","git update-index --refresh","git --git-dir=/x add a"])==["commit","add"]
    with tempfile.TemporaryDirectory() as d:
        h=d+"/h";assert hold(1000,h) and OURS in open(h).read();open(h,"w").write("2099-01-01 10:00 # somebody");assert not hold(1000,h);clear(h);assert os.path.exists(h);open(h,"w").write("1969-01-01 10:00 # old");assert hold(1000,h);clear(h);assert not os.path.exists(h);open(d+"/l","w").close();t=os.stat(d+"/l").st_mtime;assert locked(t+11,d+"/l") and not locked(t+5,d+"/l") and not locked(t,d+"/none")
    print("all good")
if __name__=="__main__":test() if sys.argv[1:]==["test"] else print(look() or "nobody commits") if sys.argv[1:]==["look"] else main(float(sys.argv[1])) if len(sys.argv)==2 else print(__doc__)
