#!/usr/bin/env python3
"""🧺️ take-what-lies-still.py <stage of new files> <name of the new stage> [part of a path]: an author at work changes a file between the laying and the look. Lays a stage anew without the files where a running Mac has another text by now, and without those of the rest that lead to one of them, so that the others need not wait. With a part of a path everything below it is left out too, for a folder somebody is at work in. Takes nothing in, changes no text; the old stage stays as it is. Prints what is left out and the new sum.
@see clear-new-files.py, own-texts.py"""
import json,os,re,shutil,subprocess,sys
T=os.path.dirname(os.path.abspath(__file__));S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/")
def leads(path,text):
    """🔗️ The files a text names by a relative path."""
    return {os.path.normpath(os.path.join(os.path.dirname(path),x)) for x in re.findall(r'''["'](\.{1,2}/[^"'\n]+|[^"'\n/]+(?:/[^"'\n]+)*\.(?:rs|json|ts|tsx|csv|tsv|mjs))["']''',text)}
def without(files,moved):
    """✂️ files: path to text. What goes out: the moved ones and, step by step, every one that leads to something that goes out."""
    out=set(moved)
    while True:
        more={p for p,t in files.items() if p not in out and leads(p,t)&out}
        if not more:return out
        out|=more
def test():
    f={"a/x.rs":'#[path = "y.rs"] mod y;',"a/y.rs":"1","a/z.rs":"2","b/w.ts":'import "../a/x.rs"'};assert without(f,{"a/y.rs"})=={"a/y.rs","a/x.rs","b/w.ts"} and without(f,{"a/z.rs"})=={"a/z.rs"} and without(f,set())==set();print("all good")
def main(old,new,busy=None):
    d=json.load(open(S+old+"/stage.json",encoding="utf8"));assert all(h is None for h in d["bases"].values()) and not d.get("deletes") and not os.path.exists(S+new)
    r=subprocess.run([sys.executable,"-I",T+"/own-texts.py",old],capture_output=True,text=True,cwd=L).stdout;moved=set(re.findall(r"^NEW ON BOTH SIDES, no landing: g1-m\d\d \| \w+ \| (.*)$",r,re.M))|{p for p in d["bases"] if os.path.lexists(L+p) or busy and busy in p}
    if "OWN TEXTS:" not in r:print("the Macs could not be asked");return 1
    f={p:open(S+old+"/tree/"+p,encoding="utf8",errors="replace").read() for p in d["bases"]};out=without(f,moved)
    for p in sorted(out):print("left out","(changed by its author, arrived, or in a folder at work)" if p in moved else "(leads to one that is left out)",p[-110:])
    keep=[p for p in d["bases"] if p not in out]
    if not keep:print("nothing is left");return 1
    for p in keep:os.makedirs(os.path.dirname(S+new+"/tree/"+p),exist_ok=True);shutil.copyfile(S+old+"/tree/"+p,S+new+"/tree/"+p)
    d.pop("yes",None);json.dump({**d,"id":new[:-6],"title":(str(d.get("title"))+"; only what lies still")[:190],"bases":{p:None for p in keep}},open(S+new+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1);print(len(keep),"of",len(f),"|",subprocess.run([sys.executable,"-I",T+"/stage-sum.py",new],capture_output=True,text=True).stdout.strip());return 0
if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["test"] else main(*sys.argv[1:]) if len(sys.argv) in(3,4) else __doc__)
