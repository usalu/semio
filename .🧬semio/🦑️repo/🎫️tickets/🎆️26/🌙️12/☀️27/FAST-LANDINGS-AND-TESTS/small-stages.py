#!/usr/bin/env python3
"""🍱️ small-stages.py <stage of new files> <first words of the new names> [HH:MM]: one file that its author has just changed stops a whole landing. Lays a stage anew as several small ones, one per place and at most eight files each, so that one that is hit stops alone. Files that lead to each other stay together. First come the places where no running Mac has sent anything since HH:MM today (09:00 when not given), then the others. Changes no text; the old stage stays. Prints name=sum of each, as clear-new-files.py takes them.
@see take-what-lies-still.py, clear-new-files.py"""
import glob,importlib.util,json,os,shutil,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));S=os.path.expanduser("~/.local/share/semio/");R="/Users/Shared/semio-store/v1/origins/"
def leads(path,text):
    s=importlib.util.spec_from_file_location("still",T+"/take-what-lies-still.py");m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m.leads(path,text)
def place(p):
    """📍️ The first five folders of a path."""
    return "/".join(p.split("/")[:-1][:5])
def parts(files,most=8):
    """🧩️ files: path to the paths it leads to. Groups of linked files, then put together by place up to `most`; a linked group is never cut."""
    at={p:p for p in files}
    def top(p):
        while at[p]!=p:p=at[p]
        return p
    for p,l in files.items():
        for q in l:
            if q in files:at[top(p)]=top(q)
    linked={}
    for p in sorted(files):linked.setdefault(top(p),[]).append(p)
    out=[]
    for g in sorted(linked.values()):
        fit=next((o for o in out if place(o[0])==place(g[0]) and len(o)+len(g)<=most),None)
        if fit is None:out.append(list(g))
        else:fit.extend(g)
    return out
def busy(since):
    """🔥️ Place to the Macs that sent something there since then."""
    out={}
    for f in glob.glob(R+"g1-m*/segments/*.jsonl"):
        if "/._" in f or os.path.getmtime(f)*1000<since:continue
        for l in open(f,encoding="utf8",errors="replace"):
            try:r=json.loads(l)
            except ValueError:continue
            if "path" in r and int(str(r.get("hlc","0")).split("-")[0])>=since:out.setdefault(place(r["path"]),set()).add(f.split("/origins/")[1].split("/")[0])
    return out
def test():
    f={"a/b/c/d/e/%d"%i:set() for i in range(10)};assert [len(g) for g in parts(f)]==[8,2]
    f={"a/b/c/d/e/x":{"z/b/c/d/e/y"},"z/b/c/d/e/y":set(),"z/b/c/d/e/w":set()};assert sorted(map(sorted,parts(f)))==[["a/b/c/d/e/x","z/b/c/d/e/y"],["z/b/c/d/e/w"]];assert place("a/b/x")=="a/b";print("all good")
def main(old,name,since="09:00"):
    d=json.load(open(S+old+"/stage.json",encoding="utf8"));assert all(h is None for h in d["bases"].values()) and not d.get("deletes") and name.startswith("left-behind-");d.pop("yes",None)
    hot=busy(time.mktime(time.strptime(time.strftime("%Y-%m-%d ")+since,"%Y-%m-%d %H:%M"))*1000);f={p:leads(p,open(S+old+"/tree/"+p,encoding="utf8",errors="replace").read()) for p in d["bases"]}
    groups=sorted(parts(f),key=lambda g:any(place(p) in hot for p in g))
    for i,g in enumerate(groups,1):
        n=f"{name}-{i:02d}-stage";assert not os.path.exists(S+n)
        for p in g:os.makedirs(os.path.dirname(S+n+"/tree/"+p),exist_ok=True);shutil.copyfile(S+old+"/tree/"+p,S+n+"/tree/"+p)
        json.dump({**d,"id":n[:-6],"title":(f"{len(g)} new files their Mac's sync left behind, in "+place(g[0]))[:190],"bases":{p:None for p in g}},open(S+n+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1)
        print(n+"="+subprocess.run([sys.executable,"-I",T+"/stage-sum.py",n],capture_output=True,text=True).stdout.split(" ")[0],"|",len(g),"|",",".join(sorted({m for p in g for m in hot.get(place(p),())})) or "quiet","|",place(g[0]))
if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["test"] else main(*sys.argv[1:]) if len(sys.argv) in(3,4) else __doc__)
