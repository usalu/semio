"""🔧 Reconcile the held-conflict review candidate against witnessed peer source."""

import difflib
import hashlib
from pathlib import Path
import re
import runpy

TICKET = Path(__file__).parent
LOCAL_PATCH = "362c47dccceb80b26ee24362db3d8feeba6dfb01664a579ce42f945a5fe4cc0e"
MATERIALISE = "🛬️materialise/🟦️.ts"
SCHEMA = "🧬️schema/🔣️.json"


def replace(text, old, updated):
    """🧷 Apply a known peer-specific fragment only at its unique occurrence."""
    if text.count(old) != 1:
        raise ValueError(f"peer hunk anchor absent or ambiguous: {old[:80]}")
    return text.replace(old, updated)


def round_ingress(text):
    """🛑 Check held publication before the peer round starts resync mutations."""
    original = ' await liftResyncV1(replica);\n const held=():PublishResultV1=>({scanned:0,published:0,deleted:0,touched:0,bytes:0,retry:paths??[]});\n'
    guarded = ' const held=():PublishResultV1=>({scanned:0,published:0,deleted:0,touched:0,bytes:0,retry:paths??[]});\n if(publicationHoldV1(replica.settings.worktree))return held();\n await liftResyncV1(replica);\n'
    return replace(text, original, guarded)


def append_open_set(text):
    """🧳 Preserve peer planned sets and refuse their pre-append write under hold."""
    original = '    const head=(await keepOpenSetV1(storeRoot,originId,events,waiting,retry,stillDiffersV1(replica),()=>phased(replica,"publish:append",()=>appendEventsV1(storeRoot,originId,events,journalRepair(replica)))))!;'
    guarded = '    if(publicationHoldV1(worktree))throw new PublicationHeldV1();\n    const head=(await keepOpenSetV1(storeRoot,originId,events,waiting,retry,stillDiffersV1(replica),()=>phased(replica,"publish:append",()=>appendUnheldV1(replica,events))))!;'
    return replace(text, original, guarded)


def finish_open_set(text):
    """🗂️ Retain deletion retries and the rebaseline marker during late hold."""
    original = ' await keepOpenSetV1(storeRoot,originId,[],[],retry,stillDiffersV1(replica),async()=>undefined);\n await settleDeletions();'
    guarded = ' if(publicationHoldV1(worktree)){retry.push(...deletions);deletions.length=0;}\n else{\n  await keepOpenSetV1(storeRoot,originId,[],[],retry,stillDiffersV1(replica),async()=>undefined);\n  await settleDeletions();\n }'
    text = replace(text, original, guarded)
    marker = ' if(rebasing&&paths===undefined&&!onlyNewPaths&&retry.length===0&&replica.queue.size===0)await rebaselineLiftV1(replica,rebased);'
    return replace(text, marker, marker.replace("if(rebasing", "if(!publicationHoldV1(worktree)&&rebasing"))


def exact_hunks(peer, patch_body, hunks):
    """📐 Apply unique exact old contexts and report all unmatched hunks."""
    original = peer.splitlines(keepends=True)
    offsets = []
    missing = []
    chunks = re.split(r"(?m)(?=^@@ )", patch_body)
    if chunks.pop(0):
        raise ValueError("unexpected patch lines before hunk")
    if len(chunks) != len(hunks):
        raise ValueError("hunk count disagrees with audited contexts")
    for (line, old), chunk in zip(hunks, chunks):
        rows = chunk.splitlines(keepends=True)[1:]
        if old != [row[1:] for row in rows if row.startswith((" ", "-"))]:
            raise ValueError("old patch contexts disagree")
        candidates = [i for i in range(len(original) - len(old) + 1) if old and original[i:i+len(old)] == old]
        if len(candidates) != 1:
            if candidates:
                raise ValueError("peer context is ambiguous")
            missing.append(line)
            continue
        index = candidates[0]
        if offsets and offsets[-1][1] > index:
            raise ValueError("peer contexts overlap")
        offsets.append((index, index + len(old), [row[1:] for row in rows if row.startswith((" ", "+"))]))
    for start, stop, replacement in reversed(offsets):
        original[start:stop] = replacement
    return "".join(original), missing


def main():
    """📦 Build only a review diff in memory from the exact peer observations."""
    source = (TICKET / "🗑️generated/hold-v4-egress.patch").read_bytes()
    if hashlib.sha256(source).hexdigest() != LOCAL_PATCH:
        raise ValueError("unexpected local review patch")
    peer = runpy.run_path(str(TICKET / "hold-peer-context.py"))
    peer["PEER_DIGESTS"][MATERIALISE] = "71a7c8db76fa8b6bb70523842002d32ac5ad29d12e9a676219c7e5593d90fff8"
    root = peer["REPLICA"]
    names = [(root / rel).as_posix() for rel in ("🟦️.ts", SCHEMA, MATERIALISE)]
    sections = re.split(r"(?m)(?=^--- a/)", source.decode())
    bodies = {}
    for section in filter(None, sections):
        before, after, body = section.split("\n", 2)
        path = before[6:]
        if after != "+++ b/" + path:
            raise ValueError("invalid review patch target")
        bodies[path] = body
    if set(bodies) != set(names):
        raise ValueError("unexpected patch scope")
    contexts = peer["contexts"]([source.decode()])
    compiled = []
    expected = {"🟦️.ts": [2660, 3078], SCHEMA: [], MATERIALISE: [21]}
    for path, data in peer["read_peer"](names):
        original = data.decode()
        updated, missing = exact_hunks(original, bodies[path], contexts[path])
        relative = Path(path).relative_to(root).as_posix()
        if missing != expected[relative]:
            raise ValueError(f"unexpected peer hunk changes for {relative}: {missing}")
        if relative == "🟦️.ts":
            updated = finish_open_set(append_open_set(round_ingress(updated)))
        if relative == MATERIALISE:
            updated = replace(updated, 'import {baseIsHeldV1,fullContents,', 'import {baseIsHeldV1,publicationHoldV1,fullContents,')
        compiled.extend(difflib.unified_diff(original.splitlines(keepends=True), updated.splitlines(keepends=True), f"a/{path}", f"b/{path}"))
        print(relative, "peer", hashlib.sha256(data).hexdigest(), "draft", hashlib.sha256(updated.encode()).hexdigest())
    patch = "".join(compiled)
    out = TICKET / "🗑️generated/hold-v4-peer.patch"
    with out.open("x") as stream:
        stream.write(patch)
    print("peer patch", hashlib.sha256(patch.encode()).hexdigest())


if __name__ == "__main__":
    main()
