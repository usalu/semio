"""🍎 Preserve inactive, content-addressed ticket executables at their original path."""
from pathlib import Path
from tempfile import TemporaryDirectory
import hashlib, json, os, re, stat, subprocess, sys

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()
def names(path):
    return subprocess.check_output(["/usr/bin/xattr",path],text=True).splitlines()
def attributes(path):
    return {name:subprocess.check_output(["/usr/bin/xattr","-px",name,path]) for name in names(path) if name not in ("com.apple.ResourceFork", "com.apple.decmpfs")}
def unused(path):
    result = subprocess.run(["/usr/sbin/lsof", "-t", "--", path], capture_output=True, timeout=15)
    return result.returncode == 1 and not result.stdout and not result.stderr
def identity(path):
    s = path.lstat()
    return s.st_dev, s.st_ino, s.st_nlink, s.st_mode, s.st_size, s.st_mtime_ns, s.st_ctime_ns
def pack(path, qualified=None):
    if path.is_symlink() or path.parent.is_symlink() or not path.is_file(): return
    before = path.stat()
    if not stat.S_ISREG(before.st_mode) or before.st_flags or before.st_nlink != 1 or before.st_blocks*512 < before.st_size*0.9: return
    if "com.apple.ResourceFork" in names(path) or not unused(path): return
    stamp = identity(path)
    expected = digest(path)
    if qualified is None:
        if not expected.startswith(path.parent.name.rsplit("-",1)[1]): raise ValueError(path)
    elif expected != qualified:
        raise ValueError(path)
    with TemporaryDirectory(dir=generated, prefix="pack-actor-") as work:
        target = Path(work)/"repo"
        subprocess.run(["/usr/bin/ditto", "--noclone", "--hfsCompression", path, target], check=True)
        after = target.stat()
        if after.st_blocks >= before.st_blocks*0.9: return
        verify = lambda s: (s.st_mode,s.st_uid,s.st_gid,s.st_size,s.st_mtime_ns)
        if verify(after) != verify(before) or attributes(path) != attributes(target) or digest(target) != expected: raise RuntimeError(path)
        if qualified is None:
            subprocess.run(["/usr/bin/codesign","--verify",target], check=True, capture_output=True)
        if identity(path) != stamp or not unused(path): return
        os.replace(target,path)
        assert digest(path) == expected
        record={"generation":path.parent.name,"sha256":expected,"allocatedBytesReleased":(before.st_blocks-after.st_blocks)*512}
        if qualified is not None: record["path"]=str(path.relative_to(generated))
        print(json.dumps(record), flush=True)


def pack_cross(cuts):
    for cut in cuts:
        if not re.fullmatch(r"[a-f0-9]{12}",cut) or cut in {"2e781fcb8680","08036a712e99","5aaddb279f60"}:
            raise ValueError(f"Expected a retired cross-release cut: {cut}")
        for platform, target, proof_name, header in (
            ("linux", "aarch64-unknown-linux-musl", "linux-capsule-verified", b"\x7fELF\x02\x01\x01"),
            ("windows", "x86_64-pc-windows-gnullvm", "windows-rebuild-verified", b"MZ"),
        ):
            routes = generated / "routes"
            subject_file = routes / f"{cut}-{platform}-subject.json"
            proof_file = routes / f"{cut}-{proof_name}.json"
            if not subject_file.is_file() or not proof_file.is_file():
                continue
            subject = json.loads(subject_file.read_bytes())
            proof = json.loads(proof_file.read_bytes())
            path = Path(subject["binary"])
            identity = subject["sha256"]
            source = proof.get("source") if platform=="linux" else proof.get("source",{}).get("sourceDigest")
            proof_identity = proof.get("binary") if platform=="linux" else proof.get("sha256")
            if source is None or proof_identity is None:
                continue
            if (source != subject["cut"] or not source.startswith(cut) or subject["target"] != target or
                identity != proof_identity or path.resolve(strict=True) != path or
                path.parent != generated/f"{platform}-release"/cut/identity[:16] or
                path.name != ("repo" if platform=="linux" else "repo.exe") or path.stat().st_size != subject["bytes"]):
                raise ValueError(f"Cross-release proof differs: {cut} {platform}")
            with path.open("rb") as stream:
                if stream.read(len(header)) != header:
                    raise ValueError(f"Cross-release executable header differs: {path}")
            pack(path,identity)

if sys.platform != "darwin": raise SystemExit("APFS compression requires macOS")
if sys.argv[1:2] == ["--cross-retired"]:
    pack_cross(sys.argv[2:])
else:
    for name in sys.argv[1:]:
        if not re.fullmatch(r"[a-z0-9-]+-[0-9a-f]{12}",name): raise ValueError(name)
        pack(generated/"cs"/name/"repo")
