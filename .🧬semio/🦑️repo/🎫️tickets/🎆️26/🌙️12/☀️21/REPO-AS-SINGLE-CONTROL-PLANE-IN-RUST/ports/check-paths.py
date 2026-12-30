"""🧭️Lists the relative paths that a rehearsed tree no longer resolves although the base tree did: Rust `#[path]` and included files, TypeScript relative imports. Cargo paths are checked by `rehearsal/rehearse.py`.
Usage: python3 -I ports/check-paths.py <base> <work>"""
import os,pathlib,re,sys

SKIPPED={"node_modules",".git",".cache","target","🗑️generated"}
RUST=re.compile(r'(?:#\[path\s*=\s*|\b(?:include|include_str|include_bytes|fixture_text|fixture_bytes)!\(\s*)"([^"\n]+)"')
TYPESCRIPT=re.compile(r'(?:\bfrom\s+|\bimport\s*\(\s*|^import\s+)"(\.{1,2}/[^"\n?#]+)"',re.M)


def unresolved(root):
    found,read=set(),0
    for folder,folders,files in os.walk(root):
        folders[:]=[name for name in folders if name not in SKIPPED and not name.endswith("tickets")]
        here=pathlib.Path(folder)
        for name in files:
            pattern=RUST if name.endswith(".rs") else TYPESCRIPT if name.endswith((".ts",".tsx")) else None
            if not pattern: continue
            for target in pattern.findall((here/name).read_text(encoding="utf-8",errors="replace")):
                if "{" in target: continue
                read+=1
                if not os.path.exists(os.path.normpath(here/target)): found.add(f"{os.path.relpath(here/name,root)} → {target}")
    return found,read


base,work=map(pathlib.Path,sys.argv[1:3])
before,_=unresolved(base)
after,read=unresolved(work)
fresh=sorted(after-before)
for line in fresh: print(line)
print(f"{read} relative paths read, {len(before)} unresolved before, {len(fresh)} newly unresolved")
