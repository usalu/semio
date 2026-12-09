#!/usr/bin/env python3.12
"""Internal module dependency matrix of repo_cli: which sibling modules each #[path] module tree references (super::X, crate::repo_cli::X, super::super::X) and its active line count."""
import os,re,sys
root=os.getcwd()
C="🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🦀️.rs"
src=open(C,encoding="utf8").read()
mods={}
for m in re.finditer(r'#\[path = "([^"]+)"\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod (\w+)',src):
    mods[m.group(2)]=os.path.normpath(os.path.join(os.path.dirname(C),m.group(1)))
def closure(f,seen):
    f=os.path.normpath(f)
    if f in seen or not os.path.isfile(f):return
    seen.add(f);s=open(f,encoding="utf8").read();d=os.path.dirname(f)
    s=re.sub(r'#\[cfg\(test\)\]\s*(?:#\[path[^\]]*\]\s*)?(?:pub\s+)?mod\s+\w+\s*(?:;|\{)','',s)
    for m in re.finditer(r'#\[path\s*=\s*"([^"]+)"\]',s):
        closure(os.path.join(d,m.group(1)),seen)
names=set(mods)|{"version","session_store","store_gate","host_profile","host_capacity","file_claims","lease_status","installation","limits","verbs"}
for n,f in sorted(mods.items()):
    seen=set();closure(f,seen)
    text="".join(open(x,encoding="utf8").read() for x in seen if "🧪" not in x)
    refs={}
    for m in re.finditer(r'(?:crate::repo_cli::|super::super::|super::|repo_cli::)(\w+)',text):
        if m.group(1) in mods and m.group(1)!=n:refs[m.group(1)]=refs.get(m.group(1),0)+1
    for m in re.finditer(r'(?:crate::repo_cli|super::super|super|repo_cli)::\{([^;]*?)\};',text,re.S):
        body=re.sub(r'\{[^{}]*\}','',m.group(1))
        for w in re.findall(r'(?<![:\w])(\w+)(?:::|,|\s|$)',body):
            if w in mods and w!=n:refs[w]=refs.get(w,0)+1
    lines=sum(1 for x in seen if "🧪" not in x for l in open(x,encoding="utf8") if l.strip() and not l.strip().startswith("//"))
    print(f"{n:24s} files={len(seen):2d} ~lines={lines:5d} -> {', '.join(f'{k}:{v}' for k,v in sorted(refs.items()))}")
