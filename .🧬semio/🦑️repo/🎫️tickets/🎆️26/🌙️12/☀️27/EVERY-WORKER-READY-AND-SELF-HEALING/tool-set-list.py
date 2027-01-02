"""📃️ The list for `lay-tool-set.py make`: code and JSON git knows below `🦑️repo` and `🧰️framework/🔨️modules` without tests, `bunfig.toml` with what it preloads, and everything outside these folders that the front door, the preloads and the services import (reckoned by fast-landings' `door-whole-there.py`). Files that stand in no journal with the text they have now, or are generated, are named and left out. Usage: tool-set-list.py <out>"""
import glob,hashlib,importlib.util,json,os,re,subprocess,sys
L="/Users/ueli/Documents/semio/";D=["🧰️framework/🛍️products/🦑️repo","🧰️framework/🔨️modules"]
PRE={os.path.normpath(x) for x in re.findall(r'"(\./[^"]+\.(?:ts|mjs))"',open(L+"bunfig.toml",encoding="utf8").read())}
q=subprocess.run(["git","ls-files","-z","--",*D],cwd=L,capture_output=True,check=True).stdout.decode().split("\0")
A={p for p in q if re.search(r"\.(ts|mts|mjs|js|json|tsx)$",p) and not re.search(r"🧪️|\.test\.|🧫️",p)}|{"bunfig.toml"}|PRE
T=glob.glob(os.path.join(os.path.dirname(os.path.abspath(__file__)),"..","*","door-whole-there.py"))[0];sys.path.insert(0,os.path.dirname(T));s=importlib.util.spec_from_file_location("door",T);door=importlib.util.module_from_spec(s);s.loader.exec_module(door)
read=lambda P:{p:open(L+p,encoding="utf8").read() for p in P if os.path.isfile(L+p)}
A|=set(door.walk(read,door.ROOT+door.SERVICES+[p for p in A if p in PRE])[0])
A={p for p in A if os.path.isfile(L+p) and not os.path.islink(L+p)};S={p:hashlib.sha256(open(L+p,"rb").read()).hexdigest() for p in A};seen=set()
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if os.path.basename(f).startswith("."):continue
    for l in open(f,encoding="utf8",errors="replace"):
        try:d=json.loads(l)
        except ValueError:continue
        if d.get("path") in S and d.get("sha256")==S[d["path"]]:seen.add(d["path"])
out=sorted(p for p in A if p not in seen or "🤖️generated" in p);[print("left out:",p) for p in out];K=sorted(A-set(out));open(sys.argv[1],"w",encoding="utf8").write("\n".join(K)+"\n");print(len(K),"files,",sum(os.path.getsize(L+p) for p in K)//2**20,"MiB")
