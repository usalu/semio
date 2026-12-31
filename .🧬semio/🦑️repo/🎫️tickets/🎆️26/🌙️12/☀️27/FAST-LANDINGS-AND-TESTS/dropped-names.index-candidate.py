"""✂️ Names a stage takes out of a TypeScript file while a file outside the stage still imports them from there, directly or through `export * from`. Searches the whole tree for the names, never for the folder, because an importer may write only "../../🟦️.ts". Exit 0: none; 1: named importers would break. Usage from the checkout root: python3 -I dropped-names.py <stage> [<rollback folder: judge a landing that is live already>]"""
import json,os,re,subprocess,sys
NAME=r"[A-Za-z_$][\w$]*"
def exported(text):
    names=set(re.findall(rf"^\s*export\s+(?:declare\s+)?(?:default\s+)?(?:abstract\s+)?(?:async\s+)?(?:function\*?|const|let|var|class|type|interface|enum|namespace)\s+({NAME})",text,re.M))
    for block in re.findall(r"^\s*export\s+(?:type\s+)?\{([^}]*)\}",text,re.M):names|={part.split(" as ")[-1].replace("type ","").strip() for part in block.split(",") if part.strip()}
    for line in re.findall(r"^\s*export\s+(?:const|let|var)\s+(.*)$",text,re.M):names|=set(re.findall(rf"(?:^|,)\s*({NAME})\s*(?::[^=,]+)?=(?!=|>)",line))
    return names
def plain(spec):
    return re.sub(r"\\u\{([0-9a-fA-F]{1,6})\}",lambda k:chr(int(k[1],16)),spec).split("?")[0]
def leads(importer,spec):
    path=os.path.normpath(os.path.join(os.path.dirname(importer),plain(spec)))
    return {path,path+".ts",path+".tsx",path+"/index.ts",re.sub(r"\.js$",".ts",path)}
import importlib.util
def tree_index():
    """🗂️ The index of who names whom, refreshed; `None` when the old search has to run."""
    try:
        sys.dont_write_bytecode=True;spec=importlib.util.spec_from_file_location("tree_index","/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/tree-index.py");module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
    except OSError as error:print(f"tree index not usable ({error}); searching the old way",file=sys.stderr);return None
    index=module.ready()
    if index:index.unusable=(module.Unusable,module.sqlite3.Error)
    return index
ROOTS=["✏️s","🌎️hub","🎓️teaching","♻️mit-bestand","🏢️semio-tech","🧰️framework"]
def grep(words,*options):
    run=subprocess.run(["rg","-l","--no-messages","-j4","-tts","-g","!node_modules","-g","!🗑️generated",*options,*(x for w in words for x in("-e",w)),"--",*(r for r in ROOTS if os.path.isdir(r))],capture_output=True,text=True)
    if run.returncode>1:raise SystemExit("rg failed: "+run.stderr[:200])
    return run.stdout.split("\n")[:-1]
def broken(before,after,read,index=None):
    """🔎️ `before` and `after` map a path to its text (None: gone); `read` gives the text of any file as it will be."""
    found=[]
    for path,old in before.items():
        if not re.search(r"\.(ts|tsx|mts)$",path):continue
        gone=exported(old)-exported(after.get(path) or "")
        if not gone or re.search(r"^\s*export\s+\*\s+from",after.get(path) or "",re.M):
            if gone:print("NOTE",path[-70:],"re-exports another file; not judged:",", ".join(sorted(gone))[:200])
            continue
        targets={path};stars=grep([r"export \* from"]) if gone and not index else []
        for _ in range(4):
            more=index.stars(targets,after)-targets if index else {f for f in stars if f not in targets for s in re.findall(r"export\s+\*\s+from\s+[\"'](\.[^\"']+)[\"']",read(f) or "") if leads(f,s)&targets}
            if not more:break
            targets|=more
        if index:found+=[(user,path,names) for user,names in index.importers(gone,targets,after)]
        for user in [] if index else grep(sorted(gone),"-w","-F"):
            for names,spec in re.findall(r"(?:import|export)\s+(?:type\s+)?(?:[\w$]+\s*,\s*)?\{([^}]*)\}\s*from\s*[\"'](\.[^\"']+)[\"']",read(user) or ""):
                wanted={n.split(" as ")[0].replace("type ","").strip() for n in names.split(",")}&gone
                if wanted and leads(user,spec)&targets:found.append((user,path,sorted(wanted)))
    return found
def main():
    stage=os.path.expanduser("~/.local/share/semio/")+sys.argv[1].rstrip("/").split("/")[-1];manifest=json.load(open(stage+"/stage.json"));deletes=set(manifest.get("deletes") or [])
    text=lambda p:open(p,encoding="utf8",errors="replace").read() if os.path.isfile(p) else None
    old=sys.argv[2].rstrip("/")+"/" if len(sys.argv)>2 else ""
    paths={p for p in manifest["bases"] if text(old+p) is not None}|deletes
    after={p:None if p in deletes else text(f"{stage}/tree/{p}") for p in set(manifest["bases"])|deletes}
    previous={p:text(old+p) or "" for p in paths};read=lambda p:after[p] if p in after else text(p);index=tree_index()
    try:rows=broken(previous,after,read,index)
    except index.unusable if index else () as error:print(f"tree index not usable ({error}); searching the old way",file=sys.stderr);rows=broken(previous,after,read)
    for user,path,names in rows:print("STOP",user[-110:],"imports",", ".join(names),"from",path[-80:])
    print(len(rows),"importer(s) would break");sys.exit(1 if rows else 0)
if __name__=="__main__":main()
