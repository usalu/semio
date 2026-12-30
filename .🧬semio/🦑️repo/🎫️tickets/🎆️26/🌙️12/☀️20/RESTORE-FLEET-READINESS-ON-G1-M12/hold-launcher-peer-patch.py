"""🧷 Reconcile the launcher hold draft against exact pinned peer bytes in memory."""
import difflib
import hashlib
import importlib.util
from pathlib import Path
import re
import subprocess
import sys

sys.dont_write_bytecode=True
here=Path(__file__).parent

def load(name,file):
    """🧩 Load a ticket input without copying repository sources."""
    spec=importlib.util.spec_from_file_location(name,here/file)
    module=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module

peer=load("peer","hold-peer-context.py")
draft=load("draft","hold-launcher-patch.py")

def apply_exact(original,patch):
    """📐 Check the old lines at each recorded location and reconstruct the new text."""
    old=original.splitlines(keepends=True)
    lines=patch.splitlines(keepends=True)
    result=[]
    cursor=0
    i=2
    while i<len(lines):
        match=re.fullmatch(r"@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@(?:.*)\n",lines[i])
        if match is None:raise ValueError("bad hunk header")
        position=int(match.group(1))-1
        if position<cursor:raise ValueError("overlapping hunks")
        result.extend(old[cursor:position]);cursor=position;i+=1
        old_count=new_count=0
        while i<len(lines) and not lines[i].startswith("@@ "):
            sign=lines[i][:1]
            if sign not in (" ","+","-"):raise ValueError("bad hunk line")
            value=lines[i][1:]
            if sign in (" ","-"):
                if cursor>=len(old) or old[cursor]!=value:raise ValueError("peer hunk mismatch")
                cursor+=1;old_count+=1
            if sign in (" ","+"):result.append(value);new_count+=1
            i+=1
        if old_count!=int(match.group(2) or 1) or new_count!=int(match.group(4) or 1):raise ValueError("hunk length mismatch")
    return "".join(result+old[cursor:])

def main():
    """🔐 Pin, transform, check and emit a patch without retaining peer source."""
    path=(peer.REPLICA/"🥾️entry/🟨️.mjs").as_posix()
    raw=dict(peer.read_peer([path]))[path]
    before=raw.decode("utf8")
    if before.encode("utf8")!=raw:raise ValueError("source encoding changed")
    after=draft.replace_once(before,"readdirSync,readFileSync,realpathSync","readdirSync,readFileSync,readSync,realpathSync")
    anchor='const engineWordV1=entry=>{try{return readFileSync(join(entry,"engine"),"utf8").trim()||"auto";}catch{return "auto";}};\n\n'
    after=draft.replace_once(after,anchor,anchor+draft.reader)
    after=draft.replace_once(after," const run=async(spec)=>{\n",draft.guard)
    recovery=' if(settleDeadRecoveryV1(root,context.storeRoot(),native!==undefined)==="abandon")'
    after=draft.replace_once(after,recovery,' if(!publicationHoldMayStartV1(entry,root,native))return publicationBlocked();\n'+recovery)
    fallback='  say(`The native daemon does not start (${first.reason}), the script daemon runs instead / Der native Daemon startet nicht (${first.reason}), stattdessen läuft der Skript-Daemon`);\n'
    after=draft.replace_once(after,fallback,'  if(!publicationHoldMayStartV1(entry,root,undefined))return publicationBlocked();\n'+fallback)
    patch="".join(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile="a/"+path,tofile="b/"+path))
    if apply_exact(before,patch)!=after:raise ValueError("patch reconstruction mismatch")
    subprocess.run(["repo","tools","exec","--light","node","--","--input-type=module","--check","-"],input=after.encode(),check=True,timeout=15)
    output=here/"hold-launcher-peer.patch"
    with output.open("x",encoding="utf8",newline="") as stream:stream.write(patch)
    print("peer_sha256",hashlib.sha256(raw).hexdigest())
    print("patch_sha256",hashlib.sha256(patch.encode()).hexdigest())
    print("exact in-memory patch reconstruction and module syntax passed")

if __name__=="__main__":main()
