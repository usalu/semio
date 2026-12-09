#!/usr/bin/env python3
"""Migrates the Rust files of raw-senders/files.txt that end a spawned child with `child.kill()` to `kill_child` of the shared termination crate; dry run unless --apply. Usage: migrate.py [--apply] (from the repository root). Files with another form of signal are only listed."""
import os,re,sys
apply="--apply" in sys.argv
LIST="🧰️framework/🔨️modules/🏃️process/🪓️termination/🧪️tests/🔭️raw-senders/files.txt"
SHARED="🧰️framework/🔨️modules/🏃️process/🪓️termination/📦️packages/🦀️rust"
CRATE="semio-framework-process-owned-child"
CALL=re.compile(r"\bchild\.kill\(\)")
def crate_of(path):
    d=os.path.dirname(path)
    while d:
        for name in ("Cargo.toml","📦️packages/🦀️rust/Cargo.toml"):
            c=os.path.join(d,name)
            if os.path.exists(c):return c
        d=os.path.dirname(d)
manual=[]
for path in [l for l in open(LIST,encoding="utf8").read().split("\n") if l.endswith(".rs")]:
    if path.startswith(SHARED.rsplit("/",3)[0]+"/🦀️.rs"):continue
    text=open(path,encoding="utf8").read()
    head,sep,tail=text.partition("#[cfg(test)]")
    if not CALL.search(head):manual.append(path);continue
    new=CALL.sub(lambda m:f'{CRATE.replace("-","_")}::kill_child(&mut child, "cancellation")',head)+sep+tail
    cargo=crate_of(path)
    toml=open(cargo,encoding="utf8").read()
    if CRATE not in toml:
        relative=os.path.relpath(SHARED,os.path.dirname(cargo))
        line=f'{CRATE} = {{ path = "{relative}" }}'
        toml=re.sub(r"(\[dependencies\]\n)",lambda m:m.group(1)+line+"\n",toml,count=1)
    print(("apply " if apply else "plan  ")+path+" -> "+cargo)
    if apply:
        open(path,"w",encoding="utf8").write(new);open(cargo,"w",encoding="utf8").write(toml)
print("manual (other form of signal):")
for path in manual:print("  "+path)
