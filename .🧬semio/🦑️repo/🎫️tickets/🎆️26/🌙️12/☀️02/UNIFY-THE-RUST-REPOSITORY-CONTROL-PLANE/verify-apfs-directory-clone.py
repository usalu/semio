"""🧬 Compare APFS clonefile and the current cp clone on private owned inputs."""
import ctypes, errno, hashlib, json, os, pwd, shutil, stat, subprocess, tempfile, time
from pathlib import Path

ticket = Path(__file__).resolve().parent
base = ticket / "🗑️generated"
lib = ctypes.CDLL("/usr/lib/libSystem.B.dylib", use_errno=True)
clone = lib.clonefile
clone.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_uint32]
clone.restype = ctypes.c_int
copyfile = lib.copyfile
copyfile.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_void_p, ctypes.c_uint32]
copyfile.restype = ctypes.c_int
COPYFILE_ALL = (1 << 0) | (1 << 1) | (1 << 2) | (1 << 3)
COPYFILE_RECURSIVE = 1 << 15
COPYFILE_EXCL = 1 << 17
COPYFILE_NOFOLLOW = (1 << 18) | (1 << 19)
COPYFILE_CLONE = 1 << 24
COPYFILE_FLAGS = COPYFILE_ALL | COPYFILE_RECURSIVE | COPYFILE_EXCL | COPYFILE_NOFOLLOW | COPYFILE_CLONE
lib.setxattr.argtypes = [ctypes.c_char_p,ctypes.c_char_p,ctypes.c_void_p,ctypes.c_size_t,ctypes.c_uint32,ctypes.c_int]
lib.getxattr.argtypes = [ctypes.c_char_p,ctypes.c_char_p,ctypes.c_void_p,ctypes.c_size_t,ctypes.c_uint32,ctypes.c_int]
def set_attribute(path, value):
    assert lib.setxattr(os.fsencode(path), b"org.semio.clone-test", value, len(value), 0, 0) == 0
def get_attribute(path):
    buffer = ctypes.create_string_buffer(100)
    size = lib.getxattr(os.fsencode(path), b"org.semio.clone-test", buffer, 100, 0, 0)
    assert size >= 0
    return buffer.raw[:size]


def call(source, target):
    ctypes.set_errno(0)
    code = clone(os.fsencode(source), os.fsencode(target), 0)
    return {"code": code, "errno": ctypes.get_errno() if code else 0}

def inventory(root):
    rows = {}
    for path in sorted(root.rglob("*")):
        rel = str(path.relative_to(root))
        item = path.lstat()
        mode = stat.S_IMODE(item.st_mode)
        if stat.S_ISLNK(item.st_mode): rows[rel] = ["link", mode, os.readlink(path)]
        elif stat.S_ISDIR(item.st_mode): rows[rel] = ["directory", mode]
        else: rows[rel] = ["file", mode, hashlib.sha256(path.read_bytes()).hexdigest()]
    return rows

with tempfile.TemporaryDirectory(prefix="apfs-clone-", dir=base) as raw:
    root = Path(raw)
    source = root / "source"
    source.mkdir(mode=0o750)
    for index in range(120):
        directory = source / f"d{index:03}"
        directory.mkdir(mode=0o750)
        for number in range(12):
            path = directory / f"f{number:02}"
            path.write_bytes((f"{index}:{number}\n" * 32).encode())
            path.chmod(0o755 if number == 0 else 0o640)
    (source / "empty").mkdir(mode=0o711)
    os.symlink("d000/f00", source / "relative")
    os.symlink("missing", source / "dangling")
    os.link(source / "d001/f01", source / "hardlink")
    os.utime(source / "d001/f01", ns=(1600000000123456789, 1600000000123456789))
    metadata_file = source / "d001/f01"
    metadata_dir = source / "d001"
    set_attribute(metadata_file, b"file-xattr")
    set_attribute(metadata_dir, b"dir-xattr")
    owner = pwd.getpwuid(os.getuid()).pw_name
    acl = f"user:{owner} allow read"
    for path in (metadata_file, metadata_dir):
        step = subprocess.run(["/bin/chmod", "+a", acl, str(path)], capture_output=True)
        assert step.returncode == 0, step.stderr
    os.utime(metadata_dir, ns=(1600000000123456789, 1600000000123456789))
    def acl_entries(path):
        out = subprocess.run(["/bin/ls", "-led", str(path)], capture_output=True, check=True, text=True).stdout.splitlines()
        return [line.strip() for line in out[1:]]
    expected = inventory(source)
    runs = {"clonefile": [], "copyfile": [], "cp-cR": [], "native-worker": []}
    removal = {method: [] for method in runs}
    evidence = {}
    for iteration in range(6):
        for method in (["clonefile", "copyfile", "native-worker", "cp-cR"] if iteration % 2 == 0 else ["cp-cR", "native-worker", "copyfile", "clonefile"]):
            target = root / f"{method}-{iteration}"
            start = time.perf_counter()
            if method == "clonefile": result = call(source, target)
            elif method == "native-worker":
                process = subprocess.run([os.environ["SEMIO_NATIVE_CLONE_TEST_REPO"], "--clone-source-snapshot-v1"], input=json.dumps({"source": str(source), "target": str(target)}).encode(), capture_output=True)
                result = {"code": process.returncode, "stderr": process.stderr.decode(errors="replace")}
                assert json.loads(process.stdout) == {"cloned": True}
            elif method == "copyfile":
                ctypes.set_errno(0)
                code = copyfile(os.fsencode(source), os.fsencode(target), None, COPYFILE_FLAGS)
                result = {"code": code, "errno": ctypes.get_errno() if code else 0}
            else:
                process = subprocess.run(["/bin/cp", "-cR", str(source), str(target)], capture_output=True)
                result = {"code": process.returncode, "stderr": process.stderr.decode(errors="replace")}
            elapsed = (time.perf_counter() - start) * 1000
            assert result["code"] == 0, (method, result)
            assert inventory(target) == expected, method
            if iteration == 0:
                evidence[method] = {"rootMode": oct(stat.S_IMODE(target.stat().st_mode)), "hardlinksPreserved": (target/"hardlink").stat().st_ino == (target/"d001/f01").stat().st_ino, "copyOnWrite": None, "fileMtimeNs": (target/"d001/f01").stat().st_mtime_ns, "sourceMtimeNs": (source/"d001/f01").stat().st_mtime_ns}
                checks = []
                for name in ("d001/f01", "d001"):
                    original, copied = source/name, target/name
                    src_stat, dst_stat = original.stat(), copied.stat()
                    item = {"path":name, "sourceUid":src_stat.st_uid, "targetUid":dst_stat.st_uid, "sourceGid":src_stat.st_gid, "targetGid":dst_stat.st_gid, "distinctInode":src_stat.st_ino != dst_stat.st_ino, "sourceMtimeNs":src_stat.st_mtime_ns, "targetMtimeNs":dst_stat.st_mtime_ns, "xattrEqual":get_attribute(original) == get_attribute(copied), "aclEqual":acl_entries(original) == acl_entries(copied)}
                    checks.append(item)
                evidence[method]["metadata"] = checks
                before = (source/"d000/f00").read_bytes()
                (target/"d000/f00").write_bytes(b"changed")
                evidence[method]["copyOnWrite"] = (source/"d000/f00").read_bytes() == before
            runs[method].append(round(elapsed, 2))
            started_remove = time.perf_counter()
            shutil.rmtree(target)
            removal[method].append(round((time.perf_counter() - started_remove) * 1000, 2))
    existing = root / "exists"; existing.mkdir()
    evidence["errors"] = {"destinationExists": call(source, existing), "sourceMissing": call(root/"missing", root/"absent")}
    result = {"files": 1441, "directories": 122, "runsMs": runs, "removalMs": removal, "checks": evidence, "sameVolume": source.stat().st_dev == root.stat().st_dev}
    (base / "routes/apfs-directory-clone-metadata-measurement-v3.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps(result, indent=2))
