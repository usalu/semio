"""🧪️ `land.py` on a copy of a candidate's base: others' edits survive landing and back-out, a true conflict writes nothing."""
import pathlib, subprocess, sys, tempfile
import land

NAME = sys.argv[1]
base, new = land.trees(NAME)


def run(root, *flags):
    return subprocess.run([sys.executable, str(land.TICKET / "land.py"), NAME, "--root", str(root), "--partial", *flags], capture_output=True, text=True)


def snapshot(root):
    return {path: land.read(root / path) for path in set(base) | set(new)}


locks = [path for path in sorted(base) if path.endswith("Cargo.lock") and path in new]
FOREIGN = '[[package]]\nname = "zz-foreign"\nversion = "9.9.9"\nsource = "registry+x"\nchecksum = "00"'


def refreshed(content):
    """🔄️ The lockfile as a later cargo run could leave it: one more third-party package, used by one workspace package."""
    header, blocks = land.lock(content)
    user = next(block for block in blocks if land.field(block, "source") is None and land.dependencies(block))
    blocks[blocks.index(user)] = land.with_dependencies(user, {**land.dependencies(user), "zz-foreign": "zz-foreign"})
    return ("\n\n".join([header, *blocks, FOREIGN]) + "\n").encode()


for path in locks:
    for side in (base, new):
        header, blocks = land.lock(side[path])
        assert ("\n\n".join([header, *blocks]) + "\n").encode() == side[path], f"{path} does not round-trip"
    there, reason = land.merge_lock(refreshed(base[path]), base[path], new[path])
    assert reason is None, (path, reason)
    held = land.lock(there)[1]
    assert land.third_party(held) == sorted(land.third_party(land.lock(base[path])[1]) + [FOREIGN]), path
    ours = land.workspace(held)
    for name, block in land.workspace(land.lock(new[path])[1]).items():
        assert set(land.dependencies(block)) <= set(land.dependencies(ours[name])), (path, name)
    assert land.merge_lock(there, base[path], new[path]) == (there, None), f"{path} applied twice"
    back, reason = land.merge_lock(there, new[path], base[path])
    assert reason is None and back == refreshed(base[path]), (path, reason)


with tempfile.TemporaryDirectory() as scratch:
    registry, root = "📋️build-owners.json", pathlib.Path(scratch)
    (root / "there").mkdir()
    (root / "there/📋️project.json").write_bytes(b"{}")
    named = land.unlisted(root, {registry: b'{"a": "there/\xf0\x9f\x93\x8b\xef\xb8\x8fproject.json", "b": "gone/x.json"}'})
    assert [entry for _, entry in named] == ["names gone/x.json, which would not exist"], named
    for path, content in base.items():
        (root / path).parent.mkdir(parents=True, exist_ok=True)
        (root / path).write_bytes(content)
    edited = next(path for path in sorted(base) if path in new and not path.endswith((".lock", ".toml", ".json")) and base[path].count(b"\n") > 40 and new[path].split(b"\n")[:3] == base[path].split(b"\n")[:3])
    (root / edited).write_bytes(b"other worker's line\n" + base[edited])
    before = snapshot(root)
    assert run(root).returncode == 0 and snapshot(root) == before, "preview writes nothing"
    clashing = next((path for path in sorted(new) if path not in base), None) or next((path for path in sorted(new) if path != edited and not path.endswith((".lock", ".toml", ".json"))), edited)
    (root / clashing).parent.mkdir(parents=True, exist_ok=True)
    (root / clashing).write_bytes(b"someone else's file\n")
    refused = run(root, "--write")
    assert refused.returncode == 1 and clashing in refused.stdout and (clashing == edited or land.read(root / edited) == before[edited]), refused.stdout
    if clashing in base:
        (root / clashing).write_bytes(base[clashing])
    else:
        (root / clashing).unlink()
    landed = run(root, "--write")
    assert landed.returncode == 0, landed.stdout + landed.stderr
    assert land.read(root / edited) == b"other worker's line\n" + new[edited]
    assert all(land.read(root / path) == new.get(path) for path in set(base) | set(new) if path != edited)
    assert "0 to write" in run(root).stdout, "a second landing is a no-op"
    backed = run(root, "--back-out", "--write")
    assert backed.returncode == 0 and snapshot(root) == before, backed.stdout + backed.stderr
    print("ok", NAME, len(set(base) | set(new)), "files,", len(locks), "lockfiles")
