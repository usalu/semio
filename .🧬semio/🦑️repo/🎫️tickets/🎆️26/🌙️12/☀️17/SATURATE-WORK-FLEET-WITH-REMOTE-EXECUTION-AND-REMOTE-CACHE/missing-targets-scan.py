"""🧭️ Lists TypeScript imports, Rust `mod`/`#[path]`/`include!` targets and Cargo members that name a file this machine lacks, for files put into the replica since a time (Cargo manifests: all), with the origin that last wrote the importer and the origins that ever put the target. Usage: missing-targets-scan.py <root> <since-epoch-ms>. Read-only."""
import glob,json,os,posixpath,re,subprocess,sys
os.chdir(sys.argv[1]); since=int(sys.argv[2]); latest={}; put={}; deleted={}
for segment in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    origin=segment.split("/")[-3]
    for line in open(segment,errors="replace"):
        try: event=json.loads(line); at=int(event["hlc"].split("-")[0]); path=event["path"]
        except (ValueError,KeyError): continue
        if event.get("operation")=="put":
            put.setdefault(path,{})[origin]=max(at,put.get(path,{}).get(origin,0))
            if latest.get(path,(0,))[0]<at: latest[path]=(at,origin)
        elif deleted.get(path,(0,))[0]<at: deleted[path]=(at,origin)
skip=re.compile(r"🗑️generated|🎫️tickets|node_modules|/target/")
def text(path):
    with open(path,errors="replace") as handle: return handle.read()
def typescript(path,body):
    for name in re.findall(r'''^\s*(?:import|export)\b[^"'`\n]*?\bfrom\s*["'](\.{1,2}/[^"'\n]+)["']|^\s*import\s*["'](\.{1,2}/[^"'\n]+)["']|\bimport\(\s*["'](\.{1,2}/[^"'\n]+)["']\s*\)''',body,re.M):
        base=posixpath.normpath(posixpath.join(posixpath.dirname(path),next(filter(None,name)).split("?")[0]))
        yield [base+end for end in ("",".ts",".tsx",".js",".mjs",".d.ts",".json","/🟦️.ts","/index.ts")]
def rust(path,body):
    body="\n".join(line for line in body.split("\n") if not line.lstrip().startswith("//"))
    home=posixpath.dirname(path)
    for name in re.findall(r'^\s*#\[path\s*=\s*"([^"]+)"\]\s*\n(?:\s*#\[[^\n]*\]\s*\n)*\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*;',body,re.M)+re.findall(r'\binclude(?:_str|_bytes)?!\(\s*"([^"{}$]+)"\s*\)',body):
        yield [posixpath.normpath(posixpath.join(home,name))]
def cargo(path,body):
    home=posixpath.dirname(path); block=re.search(r"^members\s*=\s*\[(.*?)\]",body,re.M|re.S)
    for name in re.findall(r'"([^"*]+)"',block.group(1)) if block else []: yield [posixpath.normpath(posixpath.join(home,name,"Cargo.toml"))]
    for name in re.findall(r'\bpath\s*=\s*"([^"]+)"',body):
        base=posixpath.normpath(posixpath.join(home,name)); yield [base,base+"/Cargo.toml"]
tracked=subprocess.run(["git","ls-files","-z","-co","--exclude-standard","--","*Cargo.toml"],capture_output=True,text=True).stdout.split("\0")
rows=[(path,at,origin) for path,(at,origin) in latest.items() if at>=since]+[(path,*latest.get(path,(0,"-"))) for path in tracked if path and latest.get(path,(0,))[0]<since]
for path,at,origin in sorted(rows,key=lambda row:(row[2],row[0])):
    kind=typescript if re.search(r"\.(ts|tsx|mjs|mts|js)$",path) else rust if path.endswith(".rs") else cargo if path.endswith("Cargo.toml") else None
    if kind is None or skip.search(path) or not os.path.isfile(path) or "🧫️fixtures" in path: continue
    for choices in kind(path,text(path)):
        if choices[0].startswith("..") or any(os.path.exists(choice) for choice in choices): continue
        target=next((choice for choice in choices if choice in put),choices[0])
        print(json.dumps({"kind":kind.__name__,"origin":origin,"file":path,"missing":target,"putBy":sorted(put.get(target,{})),"deleted":deleted.get(target)},ensure_ascii=False))
