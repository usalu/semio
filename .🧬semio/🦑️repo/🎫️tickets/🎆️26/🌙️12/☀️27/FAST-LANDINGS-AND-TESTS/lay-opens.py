#!/usr/bin/env python3
"""🩹️ lay-opens.py <Mac> <name> "<title>" <path>...: lays one or two files that a Mac's sync left behind and that everybody's tools need, unchanged from that Mac, as left-behind-opens-<name>-stage, held. Only for that emergency (coordinating session, 2 January 2027, 05:49: "do it yourself and say so afterwards"). Refuses a file live has, a text that is not the sum the Mac names, and names what the text itself loads that live lacks.
@see clear-new-files.py"""
import base64,hashlib,importlib.util,json,os,re,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__))+"/";s=importlib.util.spec_from_file_location("own",T+"own-texts.py");o=importlib.util.module_from_spec(s);s.loader.exec_module(o)
def lacks(path,text,there):
    """🕳️ The files a text names by a fixed relative path that are not there."""
    names=re.findall(r"""(?:from\s*|import\s*\(?\s*|new URL\(\s*)["'](\.{1,2}/[^"']+)["']""",text);return sorted({p for p in(os.path.normpath(os.path.join(os.path.dirname(path),n)) for n in names) if os.path.splitext(p)[1] and not there(p)})
def main(mac,name,title,paths):
    assert 0<len(paths)<=5;n=o.S+"left-behind-opens-"+name+"-stage";assert not os.path.exists(n),"there already";rows=o.ask(mac,paths);miss=[]
    for p in paths:
        x=(rows or {}).get(p);assert x and x in o.TEXTS,("the Mac gives no text",p,x);b=base64.b64decode(o.TEXTS[x]);assert hashlib.sha256(b).hexdigest()==x and not os.path.lexists(o.L+p);o.secure("g1-"+mac,p,x);f=n+"/tree/"+p;os.makedirs(os.path.dirname(f),exist_ok=True);open(f,"wb").write(b);miss+=lacks(p,b.decode(errors="replace"),lambda q:os.path.exists(o.L+q) or q in paths)
    json.dump({"version":1,"id":"left-behind-opens-"+name,"lane":"agent","laidBy":f"fast-landings, {time.strftime('%d %B %Y, %H:%M')}, from g1-{mac}'s Mac, unchanged","title":title,"after":[],"deletes":[],"bases":{p:None for p in paths}},open(n+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1)
    subprocess.run([sys.executable,"-I",T+"held.py","--hold","left-behind-opens-"+name+"-stage","last look first"]);print(subprocess.run([sys.executable,"-I",T+"stage-sum.py","left-behind-opens-"+name+"-stage"],capture_output=True,text=True).stdout.strip());print("IT NAMES WHAT LIVE LACKS:" if miss else "everything it loads is on live",*miss,sep="\n  ");return 1 if miss else 0
if __name__=="__main__":
    if sys.argv[1:]==["test"]:assert lacks("a/b/c.ts",'import x from "../d.ts";\nconst u=new URL("./e.ts",import.meta.url);import {y} from "node:fs"',lambda p:p=="a/d.ts")==["a/b/e.ts"];print("all good")
    else:sys.exit(main(*sys.argv[1:4],sys.argv[4:]) if len(sys.argv)>4 else __doc__)
