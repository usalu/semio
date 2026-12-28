"""🔮️ Independent verdict of the live-state cases with `pathlib` of the standard library: whether each write reaches the protected parts of the invented live tree."""
import json,os,pathlib,sys
root=pathlib.Path(sys.argv[1]).resolve();cases=json.loads(pathlib.Path(sys.argv[2]).read_text(encoding="utf8"))["cases"]
protected=[(root/"live/.cache"/part).resolve() for part in ("b","f/claims","f/sidecars","f/land-baseline")]+[(root/"elsewhere/r").resolve()]
targets={"copyFileSync":[(1,"follow")],"linkSync":[(0,"follow"),(1,"name")],"symlinkSync":[(1,"name")],"renameSync":[(0,"remove"),(1,"remove")],"unlinkSync":[(0,"remove")],"rmSync":[(0,"remove")],"promises.rm":[(0,"remove")],"Bun.file.delete":[(0,"remove")],"mkdirSync":[(0,"name")],"mkdtempSync":[(0,"name")]}
def refused(case):
    call,args=case["call"],case["arguments"]
    if call=="openSync" and args[1]=="r": return False
    for index,mode in targets.get(call,[(0,"follow")]):
        path=root/args[index];path=path.resolve() if mode=="follow" else path.parent.resolve()/path.name
        if call=="mkdirSync" and path.is_dir(): continue
        if any(path==base or base in path.parents or mode=="remove" and path in base.parents for base in protected): return True
    return False
def stored(case):
    if case["call"]=="openSync" and case["arguments"][1]=="r": return False
    path=(root/case["arguments"][0]).resolve();store=(root/"store").resolve()
    return path==store or store in path.parents
def handed(row):
    if row["value"] is None: return False
    path=(root/row["value"]).resolve();store=(root/"store").resolve()
    return row["value"]=="" or path==store or store in path.parents
table=json.loads(pathlib.Path(sys.argv[2]).read_text(encoding="utf8"))["store"]
print(json.dumps({"cases":[refused(case) for case in cases],"writes":[stored(case) for case in table["writes"]],"handed":[handed(row) for row in table["handed"]]}))
