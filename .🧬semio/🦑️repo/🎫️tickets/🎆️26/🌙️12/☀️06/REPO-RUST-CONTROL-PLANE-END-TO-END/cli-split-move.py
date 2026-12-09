#!/usr/bin/env python3.12
"""Moves one command module out of the repo_cli facade: rewrites its imports, generates the crate, swaps the facade `#[path]` mod for a private alias and adds the cli dependency.
usage: cli-split-move.py <alias> <crate-name> <description> <command-file> <old-use-line> <new-use-lines> [<old>=<new> ...]"""
import os,re,subprocess,sys
T=os.path.dirname(os.path.abspath(__file__))
alias,name,desc,cmd,old_use,new_use=sys.argv[1:7]
repl=[a.split("=",1) for a in sys.argv[7:]]
C="🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli"
facade=C+"/🧭️repo-cli/🦀️.rs"
rd=lambda p:open(p,encoding="utf8").read()
def wr(p,s):open(p,"w",encoding="utf8").write(s)
s=rd(cmd)
if old_use:
    assert old_use in s,old_use
    s=s.replace(old_use,new_use)
for o,n in repl:
    assert o in s,o
    s=s.replace(o,n)
s=s.replace("pub(crate) ","pub ")
wr(cmd,s)
d=os.path.dirname(cmd)
crate=os.path.dirname(d)+"/"+os.path.basename(d)+"/📦️packages/🦀️rust"
out=subprocess.run(["python3.12",T+"/cli-split-mkcrate.py",name,desc,crate,cmd,d],capture_output=True,text=True)
if out.returncode:print(out.stderr);sys.exit(1)
f=rd(facade)
m=re.search(r'(?:#\[[^\]]*\]\s*)*#\[path = "[^"]*"\]\s*(?:#\[[^\]]*\]\s*)*(?:pub )?mod '+alias+r';\n',f)
assert m,alias
assert os.path.normpath(os.path.join(os.path.dirname(facade),re.search(r'path = "([^"]*)"',m.group(0)).group(1)))==os.path.normpath(cmd),m.group(0)
f=f.replace(m.group(0),f"use {name.replace('-','_')} as {alias};\n")
wr(facade,f)
p=C+"/📦️packages/🦀️rust/Cargo.toml"
c=rd(p)
i=c.index("semio-framework-repo-cli-launcher-context = ")
rel=os.path.relpath(crate,C+"/📦️packages/🦀️rust")
c=c[:i]+f'{name} = {{ path = "{rel}" }}\n'+c[i:]
wr(p,c)
print(out.stdout)
