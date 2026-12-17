"""Verify the exact Darwin allocation census and the disk binding-volume law."""

from hashlib import sha256
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile

compiler, sdk, capsule, workspace, disk = (Path(arg).resolve(strict=True) for arg in sys.argv[1:])
roster = json.loads((capsule / "evidence.json").read_bytes())["files"]
files = capsule / "files"
links = []
for name in ("serde", "serde_json", "semio_framework_hash"):
    archive, = files.glob(f"lib{name}-*.rlib")
    for path in (archive.with_suffix(".rmeta"), archive):
        digest = sha256()
        with path.open("rb") as stream:
            for block in iter(lambda: stream.read(65536), b""):
                digest.update(block)
        assert not path.is_symlink() and digest.hexdigest() == roster[path.name]
        links.append(f"--extern={name}={path}")

rows = json.loads((disk / "🧪️tests/🔣️binding-volume.json").read_bytes())
with sqlite3.connect(":memory:") as database:
    for row in rows:
        actual = database.execute("""
            SELECT json_extract(value,'$.name') FROM json_each(?)
            ORDER BY json_extract(value,'$.free')-json_extract(value,'$.minimum'),key
            LIMIT 1
        """, (json.dumps(row["volumes"]),)).fetchone()
        assert (actual[0] if actual else None) == row["binding"], row
print(f"SQLite agreed on {len(rows)} binding-volume cases", flush=True)

generated = Path(__file__).parent / "🗑️generated"
with tempfile.TemporaryDirectory(prefix="darwin-allocation-", dir=generated) as scratch:
    work = Path(scratch)
    abi = work / "stat.c"
    abi.write_text("""
        #include <fcntl.h>
        #include <stddef.h>
        #include <sys/stat.h>
        _Static_assert(AT_SYMLINK_NOFOLLOW == 0x20, "nofollow");
        _Static_assert(sizeof(struct stat) == 144, "size");
        _Static_assert(offsetof(struct stat, st_ino) == 8, "inode");
        _Static_assert(offsetof(struct stat, st_mtimespec) == 48, "mtime");
        _Static_assert(offsetof(struct stat, st_ctimespec) == 64, "ctime");
        _Static_assert(offsetof(struct stat, st_blocks) == 104, "blocks");
        int read_entry(int fd, const char *name, struct stat *out) {
            return fstatat(fd, name, out, AT_SYMLINK_NOFOLLOW);
        }
    """, encoding="utf-8")
    for arch in ("arm64", "x86_64"):
        assembly = work / (arch + ".s")
        subprocess.run(["/usr/bin/clang", "-isysroot", sdk, "-arch", arch, "-S", abi, "-o", assembly], check=True)
        assert ("_fstatat$INODE64" in assembly.read_text()) == (arch == "x86_64")
    print("C SDK stat layout verified for arm64 and x86_64", flush=True)
    binary = work / "workspace-law"
    env = dict(os.environ, SDKROOT=str(sdk), TMPDIR=scratch, TEMP=scratch, TMP=scratch, SEMIO_TEST_ARTIFACT_DIR=scratch,
               CARGO_MANIFEST_DIR=str(workspace / "📦️packages/🦀️rust"))
    target_lib = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
    subprocess.run([compiler, "--crate-name", "workspace_allocation_law", "--edition=2021", "--test", workspace / "🦀️.rs", "-o", binary,
                    f"-Ldependency={files}", *links, "-Zunstable-options",
                    "-Clinker-flavor=darwin-lld", f"-Clinker={target_lib.parent / 'bin/rust-lld'}"],
                   env=env, check=True)
    subprocess.run([binary, "--test-threads=2"], env=env, check=True)
    physical = (disk / "physical.rs").read_text()
    start = physical.index("pub(super) fn limiting_volume")
    stop = physical.index("pub(super) fn hard_mark", start)
    limiting = work / "binding.rs"
    expectations = ",\n".join(
        "(" + "vec![" + ",".join(
            "Volume{name:" + json.dumps(volume["name"]) +
            f".into(),free:{volume['free']},minimum:{volume['minimum']}" + "}"
            for volume in row["volumes"]
        ) + "]," + ("None" if row["binding"] is None else "Some(" + json.dumps(row["binding"]) + ")") + ")"
        for row in rows
    )
    limiting.write_text("mod actual { pub struct Volume {pub name:String,pub free:u64,pub minimum:u64}\n"
                        + physical[start:stop] + """}
        use actual::Volume;
        fn main() {
            for (volumes, expected) in [""" + expectations + """] {
                assert_eq!(actual::limiting_volume(volumes).as_ref().map(|volume| volume.name.as_str()), expected);
            }
        }
        """, encoding="utf-8")
    binding = work / "binding-law"
    subprocess.run([compiler, "--edition=2021", limiting, "-o", binding], env=env, check=True)
    subprocess.run([binding], env=env, check=True)
    print(f"Rust matched {len(rows)} binding-volume cases", flush=True)
    for source in [disk / "🦀️.rs", disk / "physical.rs", disk / "../../🧹️cache-gc/📋️status/🦀️.rs"]:
        subprocess.run([compiler, "-Zunpretty=ast-tree", "--edition=2021", source],
                       env=env, stdout=subprocess.DEVNULL, check=True)
    subprocess.run(["git", "diff", "--check", "--", workspace, disk, disk / "../../🧹️cache-gc/📋️status"], check=True)
