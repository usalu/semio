from pathlib import Path
import hashlib,json,stat

archive=Path.home()/".local/share/semio/replica-recovery/g1-m12-20261227-untracked-0820"
assert stat.S_IMODE(archive.stat().st_mode)==0o700
repo=Path.cwd()
seen=set()
changed=[]
total=0
def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream,"sha256").hexdigest()
for shard in sorted(archive.iterdir()):
    assert (shard/"captured.json").is_file()
    assert stat.S_IMODE(shard.stat().st_mode)==0o700 and stat.S_IMODE((shard/"b").stat().st_mode)==0o700
    for line in (shard/"manifest.jsonl").read_text().splitlines():
        row=json.loads(line)
        path=row["path"]
        assert path not in seen and row["stable"]
        seen.add(path)
        captured=shard/"b"/row["id"]
        assert digest(captured)==row["clone_sha256"]==row["source_sha256"]
        total+=captured.stat().st_size
        source=repo/path
        try:
            if source.is_symlink() or not source.parent.resolve().is_relative_to(repo) or digest(source)!=row["source_sha256"]:
                changed.append(path)
        except OSError:
            changed.append(path)
assert len(seen)==870 and total==3872110
print(json.dumps({"archiveReadback":len(seen),"bytes":total,"changedSinceCapture":len(changed)},ensure_ascii=False))
if changed:
    output=Path(__file__).parent/"🗑️generated"/"ut0820-after.json"
    with output.open("x") as stream:
        json.dump(changed,stream,ensure_ascii=False)
