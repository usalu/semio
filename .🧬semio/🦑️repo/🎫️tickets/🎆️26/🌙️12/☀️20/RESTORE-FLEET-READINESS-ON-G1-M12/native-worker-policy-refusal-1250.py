"""🩺️ Build a review overlay that fails closed before worker readiness I/O."""
import difflib,hashlib,re,sys
from pathlib import Path

ticket=Path(sys.argv[1])
generated=ticket/"🗑️generated"
source=generated/"native-attestation-composite-fdd3cf097fdf/overlay.patch"
base="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready"
observation=f"{base}/📐️observation/🦀️.rs"
workers=f"{base}/🩺️workers/🦀️.rs"


def replay(before, section):
    """🔍 Apply only exact-context hunks from the pinned observation section."""
    original=before.splitlines(keepends=True)
    after=[]
    cursor=0
    for line in section.splitlines(keepends=True)[2:]:
        if line.startswith("@@"):
            match=re.match(r"@@ -(\d+)(?:,\d+)? \+\d+(?:,\d+)? @@",line)
            start=int(match[1])-1
            if start<cursor:
                raise ValueError("overlapping context")
            after.extend(original[cursor:start])
            cursor=start
            continue
        if line[0] in " -":
            if original[cursor]!=line[1:]:
                raise ValueError("observation preimage moved")
            cursor+=1
        if line[0] in " +":
            after.append(line[1:])
    after.extend(original[cursor:])
    return "".join(after)


def replace_once(text,before,after):
    """📌 Refuse missing or ambiguous source insertion points."""
    if text.count(before)!=1:
        raise ValueError("unexpected source anchor")
    return text.replace(before,after,1)


def diff(name,before,after):
    """📝 Produce a normal Git-applicable review patch."""
    return "".join(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),f"a/{name}",f"b/{name}"))


raw=source.read_bytes()
if hashlib.sha256(raw).hexdigest()!="2da9e3b309635f9e6131f588054c10c46615697a046bbc81a5d62477a4e102fc":
    raise ValueError("composite base differs")
text=raw.decode()
start=text.index(f"--- a/{observation}\n")
end=text.find("\n--- a/",start)+1
if end<=start or f"--- a/{workers}\n" in text:
    raise ValueError("unexpected composite shape")
original=Path(observation).read_text()
observer=replay(original,text[start:end])
anchor="pub fn observe_named(base: &Path, name: &str, now: u64) -> io::Result<Worker> {\n"
guard="    validate_embedded_worker_read_policy().map_err(io::Error::other)?;\n"
observer=replace_once(observer,anchor,anchor+guard)
original_workers=Path(workers).read_text()
edited_workers=replace_once(original_workers,"recent_of, unanswered, valid_origin, Worker","recent_of, unanswered, valid_origin, validate_embedded_worker_read_policy, Worker")
anchor="enrich: Option<(PathBuf, EnrichmentPolicy)>, send: mpsc::Sender<Value>) -> io::Result<()> {\n"
edited_workers=replace_once(edited_workers,anchor,anchor+guard)
combined=text[:start]+diff(observation,original,observer)+text[end:]+diff(workers,original_workers,edited_workers)
target=generated/"native-worker-policy-refusal-1250.patch"
with target.open("x") as f:
    f.write(combined)
print(hashlib.sha256(target.read_bytes()).hexdigest())
