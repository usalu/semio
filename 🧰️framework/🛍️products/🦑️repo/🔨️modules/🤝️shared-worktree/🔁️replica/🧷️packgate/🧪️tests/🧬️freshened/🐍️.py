"""🧬️ Oracle of the freshened pack cases: hashlib names the packs, git itself shows that it only sets the time of a pack that holds an object it would write.

https://git-scm.com/docs/git-gc
"""
import hashlib, json, os, pathlib, subprocess, sys, tempfile

FILE = pathlib.Path(__file__).with_name("🔣️.json")


def sealed(seed, length):
    body = bytes((i * 31 + (i >> 8) * seed + seed) & 255 for i in range(length))
    return body + hashlib.sha1(body).digest()


def git_only_freshens():
    with tempfile.TemporaryDirectory() as root:
        run = lambda *words, **more: subprocess.run(["git", "-C", root, *words], check=True, capture_output=True, **more).stdout
        run("init", "-q")
        name = run("hash-object", "-w", "--stdin", input=b"freshened\n")
        run("pack-objects", "-q", ".git/objects/pack/pack", input=name)
        run("prune-packed", "-q")
        pack = next(pathlib.Path(root, ".git/objects/pack").glob("*.pack"))
        os.utime(pack, (1_700_000_000, 1_700_000_000))
        before = pack.read_bytes(), pack.stat().st_ino
        run("hash-object", "-w", "--stdin", input=b"freshened\n")
        return (pack.read_bytes(), pack.stat().st_ino) == before and pack.stat().st_mtime > 1_700_000_000


fixture = json.loads(FILE.read_text(encoding="utf8"))
found = {seed: hashlib.sha256(sealed(int(seed), fixture["bodyBytes"])).hexdigest() for seed in fixture["sha256"]}
if found != fixture["sha256"]:
    sys.exit(f"the fixture names other packs than hashlib: {found}")
if not git_only_freshens():
    sys.exit("git changed more than the time of the pack, or not even that")
print("ok")
