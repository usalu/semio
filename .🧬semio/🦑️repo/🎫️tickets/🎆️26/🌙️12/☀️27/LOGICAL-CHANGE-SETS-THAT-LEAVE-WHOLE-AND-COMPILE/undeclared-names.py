#!/usr/bin/env python3
"""🔎️ Finds undeclared names in a stage before its tests run: the runner strips types, so a name that exists nowhere only shows when its line is reached.

Usage: python3 -I undeclared-names.py <stage folder or name below ~/.local/share/semio> [--tests]

Looks at the .ts/.tsx/.mts/.cts files of <stage>/tree (test files only with --tests). Imports are read from the stage first, then from the stages it names in `after` for the files that have not landed yet (live still has their base), then from live. Nothing is copied or written.
Exit 0: every file in scope was looked at and is clean. Exit 3: the list `path:line:column code name`. Exit 4: cannot tell, with the reason (a finding wins over a reason).
Codes: TS2304, TS2552, TS2503, TS18004, TS2580-2584, TS2662, TS2663 from the compiler; TS2305/TS2724 for a name imported by a relative path that the file read does not export.
Cannot see: any other type error; exports of packages and of path aliases; an export removed by the stage and still imported by an unchanged live file; a `declare global` that no relative import of the accused file reaches and that stands in no tracked .d.ts; lines under @ts-ignore or @ts-expect-error; changed .js/.mjs files."""
import hashlib,json,os,shutil,subprocess,sys
from pathlib import Path

LIVE=next((p for p in Path(__file__).resolve().parents if (p/"node_modules"/"typescript").is_dir()),Path.home()/"Documents"/"semio")
SECONDS=120
def cannot(reason):
    print("cannot tell: "+reason);sys.exit(4)
def is_test(path):
    name=path.rsplit("/",1)[-1]
    return "🧪️tests/" in path or ".test." in name or ".spec." in name
def digest(path):
    try:return hashlib.sha256(path.read_bytes()).hexdigest()
    except OSError:return None
def beneath(stage,after,seen):
    """🪜️ The files of the stages beneath that are not live yet, the nearer stage winning."""
    found={}
    for name in after:
        folder=next((f for f in (stage.parent/name,stage.parent/(name+"-stage"),Path.home()/".local"/"share"/"semio"/name,Path.home()/".local"/"share"/"semio"/(name+"-stage")) if (f/"stage.json").is_file()),None)
        if folder is None:print(f"note: the stage '{name}' of `after` was not found, live is read for it");continue
        if folder in seen:continue
        seen.add(folder)
        try:data=json.loads((folder/"stage.json").read_text(encoding="utf8"))
        except (OSError,ValueError):print(f"note: the stage.json of '{name}' cannot be read, live is read for it");continue
        found={**beneath(folder,data.get("after") or [],seen),**found}
        for path,base in (data.get("bases") or {}).items():
            file=folder/"tree"/path
            if file.is_file() and (digest(LIVE/path)==base or path in found):found[path]=str(file.resolve())
    return found
def main(arguments):
    tests="--tests" in arguments;names=[a for a in arguments if a!="--tests"]
    if len(names)!=1 or names[0].startswith("-"):cannot("usage: undeclared-names.py <stage folder> [--tests]")
    stage=Path(names[0]).expanduser()
    if not stage.is_dir():stage=Path.home()/".local"/"share"/"semio"/names[0]
    tree=stage/"tree"
    if not tree.is_dir():cannot(f"{stage} has no tree folder")
    try:data=json.loads((stage/"stage.json").read_text(encoding="utf8"));deletes=data.get("deletes") or []
    except (OSError,ValueError) as error:cannot(f"stage.json cannot be read: {error}")
    every=sorted(Path(folder,name).relative_to(tree).as_posix() for folder,_,files in os.walk(tree) for name in files if not name.startswith("._"))
    program=[p for p in every if p.endswith((".ts",".tsx",".mts",".cts"))]
    files=[p for p in program if tests or not is_test(p)]
    scripts=[p for p in every if p.endswith((".js",".jsx",".mjs",".cjs")) and (tests or not is_test(p))]
    if scripts:print(f"not in scope: {len(scripts)} changed JavaScript file(s)")
    if len(program)>len(files):print(f"not looked at without --tests: {len(program)-len(files)} test file(s)")
    if not files:
        print("clean: no program file in scope");return 0
    bun=Path.home()/".local"/"bin"/("bun.exe" if os.name=="nt" else "bun")
    bun=str(bun) if bun.is_file() else shutil.which("bun")
    if not bun:cannot("bun was not found")
    job=json.dumps({"live":str(LIVE),"tree":str(tree.resolve()),"files":files,"deletes":deletes,"beneath":beneath(stage.resolve(),data.get("after") or [],set())})
    try:run=subprocess.run([bun,str(Path(__file__).with_suffix(".ts"))],input=job,capture_output=True,text=True,encoding="utf8",timeout=SECONDS,cwd=os.path.abspath(os.sep),env={**os.environ,"BUN_RUNTIME_TRANSPILER_CACHE_PATH":"0"})
    except subprocess.TimeoutExpired:cannot(f"the compiler did not answer within {SECONDS} s")
    except OSError as error:cannot(f"bun did not start: {error}")
    try:answer=json.loads(run.stdout)
    except ValueError:cannot(f"the compiler gave no answer (exit {run.returncode}): {run.stderr.strip()[-600:]}")
    for note in answer["notes"]:print("note: "+note)
    for f in sorted(answer["findings"],key=lambda f:(f["path"],f["line"],f["column"])):print(f"{f['path']}:{f['line']}:{f['column']} {f['code']} {f['name']}  ({f['text']})")
    for reason in answer["unsure"]:print("cannot tell: "+reason)
    if answer["findings"]:return 3
    if answer["unsure"]:return 4
    print(f"clean: {len(files)} file(s), TypeScript {answer['typescript']}");return 0
if __name__=="__main__":sys.exit(main(sys.argv[1:]))
