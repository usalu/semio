from collections import Counter
from hashlib import sha1, sha256
import json
import os
from pathlib import Path
import subprocess
import sys
import re
from tempfile import TemporaryDirectory, TemporaryFile

root = Path.home() / ".local/share/semio/replica-recovery"
index = root / "g1-m12-20261227-index-f283e3ad3fbe16c1"
head = "f7277870b18d964408cebef473913eea67e1f6ed"
environment = {**os.environ, "GIT_INDEX_FILE": str(index), "GIT_OPTIONAL_LOCKS": "0", "GIT_NO_LAZY_FETCH": "1"}
git = ["repo", "tools", "exec", "--light", "git", "--"]
diff = subprocess.run(git + ["diff", "--cached", "--raw", "--no-abbrev", "--no-renames", "-z", head], env=environment, check=True, stdout=subprocess.PIPE).stdout
kinds = Counter()
objects = {}
path_objects = {}
rows = iter(diff.split(b"\0"))
for header in rows:
    if not header:
        break
    assert header.startswith(b":")
    old_mode, mode, old_id, oid, status = header[1:].split()
    path = os.fsdecode(next(rows))
    kinds[status.decode()] += 1
    if mode == b"000000":
        continue
    path_objects[path] = oid
    expected = b"commit" if mode == b"160000" else b"blob"
    assert objects.setdefault(oid, expected) == expected
assert len(objects) > 0
query = b"\n".join(objects) + b"\n"
result = subprocess.run(git + ["cat-file", "--batch-check=%(objectname) %(objecttype) %(objectsize)"], env=environment, input=query, check=True, stdout=subprocess.PIPE).stdout.splitlines()
assert len(result) == len(objects)
resolved = Counter()
failure = []
for oid, line in zip(objects, result, strict=True):
    fields = line.split()
    if len(fields) != 3 or fields[0] != oid or fields[1] != objects[oid]:
        failure.append(line.decode())
    else:
        resolved[fields[1].decode()] += 1
print(json.dumps({"base":head,"index":index.name,"stagedChanges":kinds,"uniqueObjects":len(objects),"resolved":resolved,"missingOrWrong":len(failure),"samples":failure[:8]}))
if failure:
    raise SystemExit(1)


generated = Path(__file__).parent / "🗑️generated"
archive = root / "g1-m12-20261227-git"
with TemporaryDirectory(dir=generated, prefix="git-objects-") as directory:
    object_dir = Path(directory)
    with (archive / "manifest.jsonl").open() as manifest:
        for line in manifest:
            row = json.loads(line)
            if row["kind"] != "file" or not row["path"].startswith(".git/objects/"):
                continue
            relative = row["path"].removeprefix(".git/objects/")
            if re.fullmatch(r"(?:[a-f0-9]{2}/[a-f0-9]{38}|pack/pack-[a-f0-9]{40}\.(?:idx|pack))", relative) is None:
                continue
            saved = archive / "b" / row["id"]
            assert saved.is_file()
            link = object_dir / relative
            link.parent.mkdir(exist_ok=True)
            link.symlink_to(saved)
    saved_environment = {**environment, "GIT_OBJECT_DIRECTORY": str(object_dir), "GIT_ALTERNATE_OBJECT_DIRECTORIES": ""}
    result = subprocess.run(git + ["cat-file", "--batch-check=%(objectname) %(objecttype) %(objectsize)"], env=saved_environment, input=query, check=True, stdout=subprocess.PIPE).stdout.splitlines()
    assert len(result) == len(objects)
    missing = [oid for oid, line in zip(objects, result, strict=True) if len(line.split()) != 3]
    print(json.dumps({"archiveObjects": len(objects) - len(missing), "missingFromArchive":len(missing),"samples":[oid.decode() for oid in missing[:10]]}))
    if missing:
        raise SystemExit(1)
    content_bytes = 0
    sha256_by_oid = {}
    with TemporaryFile(dir=generated) as request:
        request.write(query)
        request.seek(0)
        with subprocess.Popen(git + ["cat-file", "--batch"], env=saved_environment, stdin=request, stdout=subprocess.PIPE) as process:
            stream = process.stdout
            for oid in objects:
                received, kind, size = stream.readline().rstrip(b"\n").split()
                assert received == oid and kind == objects[oid]
                left = int(size)
                content_bytes += left
                digest = sha1(kind + b" " + size + b"\0")
                content_digest = sha256()
                while left:
                    chunk = stream.read(min(left, 1024 * 1024))
                    assert chunk
                    digest.update(chunk)
                    content_digest.update(chunk)
                    left -= len(chunk)
                assert digest.hexdigest().encode() == oid
                sha256_by_oid[oid] = content_digest.hexdigest()
                assert stream.read(1) == b"\n"
            assert not stream.read(1)
            assert process.wait() == 0
    print(json.dumps({"contentVerified": len(objects), "verifiedBytes": content_bytes}))


if len(sys.argv) > 1:
    observation = json.loads(Path(sys.argv[1]).read_text())
    matches = Counter()
    paths = {}
    for row in observation["matches"]:
        path = row["path"]
        if row["operation"] != "put":
            relation = "peer-" + row["operation"]
        elif path not in path_objects:
            relation = "peer-put-on-staged-deletion"
        elif sha256_by_oid[path_objects[path]] == row["eventSha256"]:
            relation = "same-put-content"
        else:
            relation = "different-put-content"
        matches[relation] += 1
        paths.setdefault(relation, set()).add(path)
    print(json.dumps({"observedPeerEventRelations":matches,"distinctPathsByRelation":{key:len(value) for key,value in paths.items()}}))
