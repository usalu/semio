"""📮️ Every new file a Mac has and could not send: goes through ALL folders git or a journal knows, and into every folder below them that live does not have, leaving out what live's rules ignore. New is what is neither on live, nor in git's list, nor in any journal. Names, sizes and times only. About a thousand folders a second. Writes 🗑️generated/every-new-<Mac>.json as [time in s, bytes, path]. Replaces new-files-left-behind.py where the count must be whole. Usage, from the checkout root: python3 -I every-new-file.py <m01>…"""
import sys;"--old" in sys.argv and (sys.argv.remove("--old") or True) or sys.exit("STOPS: this older program does not say when a Mac gives no real answer (too large, left for the next call, no answer). Move it to ask_mac.py first, or run it with --old and read its numbers as at least.")
import collections,glob,json,os,subprocess,sys,time
D=os.path.dirname(os.path.abspath(__file__));g=lambda *a,i=None:subprocess.run(["git","--no-optional-locks","-c","core.quotepath=off",*a],input=i,capture_output=True,text=True).stdout.split("\0");known=set(g("ls-files","-z"))-{""}
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    for l in open(f,encoding="utf8",errors="replace"):
        try:known.add(json.loads(l).get("path",""))
        except ValueError:pass
dirs=set()
for p in known:
    d=os.path.dirname(p)
    while d not in dirs:dirs.add(d);d=os.path.dirname(d)
ignored=lambda P:set(g("check-ignore","--no-index","--stdin","-z",i="\0".join(P)+"\0")) if P else set()
for m in sys.argv[1:]:
    todo=sorted(dirs);seen=set(dirs);new=[];deeper=set();asked=silent=0;t0=time.time()
    while todo or deeper:
        if not todo:
            x=sorted(deeper);deeper=set();i=ignored(x);todo=[d for d in x if d not in i]
            if not todo:break
        part,todo=todo[:1000],todo[1000:];asked+=len(part);rows=None
        for _ in range(3):
            try:rows=json.loads(subprocess.run(["repo","fleet","mesh","call","g1-"+m,"listing","--json","--language=en","--input=-"],input=json.dumps({"dirs":part},ensure_ascii=False),capture_output=True,text=True,timeout=90).stdout)["result"]["rows"];break
            except Exception:time.sleep(2)
        if rows is None:silent+=len(part);continue
        for w in rows:
            for e in w.get("entries",[]):
                p=(w["dir"]+"/" if w["dir"] else "")+e[0]
                if e[1]=="d":
                    if p not in seen:seen.add(p);deeper.add(p)
                elif p not in known and not os.path.lexists(p):new.append([e[3]/1000,e[2],p])
        time.sleep(.2)
    i=ignored([p for _,_,p in new]);new=sorted((x for x in new if x[2] not in i),key=lambda x:x[2]);json.dump(new,open(D+"/🗑️generated/every-new-"+m+".json","w",encoding="utf8"),ensure_ascii=False,indent=0);tk=[x for x in new if "/🎫️tickets/" in x[2]]
    print(time.strftime("%T"),m,"new and not ignored:",len(new),"|",sum(n for _,n,_ in new),"bytes | in tickets",len(tk),"| others",len(new)-len(tk),"| manifests",sum(p.endswith("Cargo.toml") for _,_,p in new),"| folders",asked,"silent",silent,"|",round(time.time()-t0),"s |",dict(collections.Counter(p.split("/")[0] for _,_,p in new).most_common(6)),flush=True)
