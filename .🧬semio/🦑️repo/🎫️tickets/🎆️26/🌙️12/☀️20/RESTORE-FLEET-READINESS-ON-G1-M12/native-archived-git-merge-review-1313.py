"""🔎 Identify overlapping archived edits in the exact native recovery candidate."""
from collections import Counter
import base64,difflib,hashlib,json,re,runpy,subprocess,tempfile
from pathlib import Path

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
source=runpy.run_path(str(ticket/"held-queue-working-delta.py"))
pinned=source["pinned"]
inputs=pinned(generated/"native-overlay-archive-projection-1310.json","643d95b75c0f9ca6bf9c4073612864b51d5d71575493e759827b9f197c087e60")
rows=[r for r in json.loads(inputs)["paths"] if r["archiveStatus"]=="different"]
names=tuple(r["path"] for r in rows)
if len(names)!=8 or len(set(names))!=8:
    raise ValueError("unexpected archived overlap scope")
helper=ticket/"native-worker-policy-rustfmt-check.py"
definition=helper.read_text().split("for name, data, digest, hunks in rendered:",1)[0]
lines=definition.splitlines(keepends=True)
for i,line in enumerate(lines):
    if line.startswith("targets="):
        lines[i]=f"targets={names!r}\n"
    if line.startswith("assert len(rendered)==2"):
        lines[i]=f"assert len(rendered)=={len(names)} and len({{r[0] for r in rendered}})=={len(names)}\n"
rendered={"__file__":str(helper)}
exec(compile("".join(lines),str(helper),"exec"),rendered)
candidate={name:(data,old_sha) for name,data,old_sha,_ in rendered["rendered"]}

def oid(data):
    """🔏 Compute a Git blob object ID from its bytes."""
    return hashlib.sha1(f"blob {len(data)}\0".encode()+data).hexdigest()

def changes(base,modified):
    """📏 Compute coordinate spans in the common patch preimage."""
    matcher=difflib.SequenceMatcher(a=base,b=modified,autojunk=True)
    return [(lo,hi) for op,lo,hi,_,_ in matcher.get_opcodes() if op!="equal"]

def intersects(left,right):
    """📌 Flag replacements and insertions that meet on the preimage."""
    a,b=left
    c,d=right
    if a==b or c==d:
        return max(a,c)<=min(b,d)
    return max(a,c)<min(b,d)

results=[]
sections=[]
total=0
for row in rows:
    name=row["path"]
    mode,object_id=row["archive"]
    after,expected_preimage=candidate[name]
    before=pinned(Path(name),expected_preimage)
    if mode not in ("100644","100755") or not re.fullmatch("[a-f0-9]{40}",object_id) or oid(before)!=row["preimage"][1] or oid(after)!=row["candidate"][1]:
        raise ValueError("unexpected native preimage or archived object")
    endpoint=f"repos/usalu/semio/git/blobs/{object_id}"
    cmd=["repo","tools","exec","--light","gh","--","api",endpoint,"--jq","{sha, size, encoding, content}"]
    out=subprocess.run(cmd,capture_output=True,check=True,timeout=12).stdout
    if len(out)>3*1024**2:
        raise ValueError("archived native blob response exceeds its budget")
    reply=json.loads(out)
    if reply["encoding"]!="base64" or reply["sha"]!=object_id:
        raise ValueError("unexpected hosted blob envelope")
    archived=base64.b64decode("".join(reply["content"].split()),validate=True)
    total+=len(archived)
    if total>5*1024**2 or reply["size"]!=len(archived) or oid(archived)!=object_id or b"\0" in archived:
        raise ValueError("archived blob size, type or name differs")
    base_lines=before.splitlines(keepends=True)
    other=changes(base_lines,archived.splitlines(keepends=True))
    ours=changes(base_lines,after.splitlines(keepends=True))
    pairs=[(a,b) for a in other for b in ours if intersects(a,b)]
    results.append({"path":name,"archive":object_id,"archiveSha256":hashlib.sha256(archived).hexdigest(),"archiveBytes":len(archived),
                    "archiveSpans":len(other),"candidateSpans":len(ours),"overlaps":pairs,"modeDiffers":mode!=row["preimage"][0]})
    with tempfile.TemporaryDirectory(prefix="nm",dir=generated) as scratch:
        base=Path(scratch)
        archived_file, preimage_file, candidate_file=(base/"a",base/"b",base/"c")
        for file,data in ((archived_file,archived),(preimage_file,before),(candidate_file,after)):
            with file.open("xb") as target:
                target.write(data)
        merge=subprocess.run(["repo","tools","exec","--light","git","--","--no-optional-locks","merge-file","--stdout","--diff3","--",
                              str(archived_file),str(preimage_file),str(candidate_file)],capture_output=True,timeout=12)
        if not 0<=merge.returncode<=127 or len(merge.stdout)>3*1024**2:
            raise ValueError("unexpected Git scratch merge result")
        merged=merge.stdout
    results[-1]["mergeStatus"]=merge.returncode
    results[-1]["mergedSha256"]=hashlib.sha256(merged).hexdigest() if not merge.returncode else None
    if not merge.returncode:
        sections.extend(difflib.unified_diff(archived.decode().splitlines(keepends=True),merged.decode().splitlines(keepends=True),f"a/{name}",f"b/{name}"))
    print(json.dumps({"completed":len(results),"total":len(rows),"mergeStatus":merge.returncode},separators=(",",":")),flush=True)
summary={"paths":len(results),"resolvedArchiveBytes":total,"pathsWithOverlaps":sum(bool(r["overlaps"]) for r in results),"pathsWithModeDrift":sum(r["modeDiffers"] for r in results)}
summary["gitConflictPaths"]=sum(bool(r["mergeStatus"]) for r in results)
if not summary["gitConflictPaths"]:
    over=pinned(generated/"native-worker-policy-refusal-1251.patch","ffb789fd3d5f30bc1ba878029605f72ce38d96e5410eeeadb15114722d5f5868").decode()
    for part in re.split(r"(?m)(?=^--- a/)",over):
        if part and part.splitlines()[0][6:] not in names:
            sections.append(part)
    archived_overlay=generated/"native-archived-branch-review-1313.patch"
    with archived_overlay.open("x") as output:
        output.write("".join(sections))
    summary["archivedOverlaySha256"]=hashlib.sha256(archived_overlay.read_bytes()).hexdigest()
f=generated/"native-archived-git-merge-review-1313.json"
with f.open("x") as handle:
    json.dump({**summary,"records":results},handle,ensure_ascii=False)
print({**summary,"sha256":hashlib.sha256(f.read_bytes()).hexdigest()})
