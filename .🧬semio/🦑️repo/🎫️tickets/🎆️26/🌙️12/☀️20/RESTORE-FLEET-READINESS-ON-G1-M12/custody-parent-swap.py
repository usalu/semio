from pathlib import Path
import json
import os
from tempfile import TemporaryDirectory

def identity(info):
    return info.st_dev, info.st_ino

def prepare(base):
    tree, peer, custody = (base / name for name in ("worktree", "other", "custody"))
    for directory in (tree / "child", peer, custody):
        directory.mkdir(parents=True)
    (tree / "child" / "note").write_bytes(b"old local")
    (peer / "note").write_bytes(b"concurrent peer")
    return tree, peer, custody

def swap_parent(tree, peer):
    (tree / "child").rename(tree / "original")
    (tree / "child").symlink_to(peer, target_is_directory=True)

def exercise(base):
    tree, peer, custody = prepare(base / "path")
    target = tree / "child" / "note"
    assert target.is_file() and not target.is_symlink()
    swap_parent(tree, peer)
    target.rename(custody / "displaced")
    assert not (peer / "note").exists()
    assert (custody / "displaced").read_bytes() == b"concurrent peer"
    assert (tree / "original" / "note").read_bytes() == b"old local"

    tree, peer, custody = prepare(base / "handle")
    flags = os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW
    target_parent = os.open(tree / "child", flags)
    custody_parent = os.open(custody, flags)
    try:
        swap_parent(tree, peer)
        assert not os.path.samestat((tree / "child").lstat(), os.fstat(target_parent))
        os.rename("note", "displaced", src_dir_fd=target_parent, dst_dir_fd=custody_parent)
        assert (peer / "note").read_bytes() == b"concurrent peer"
        assert (custody / "displaced").read_bytes() == b"old local"
        assert not (tree / "original" / "note").exists()
        try:
            new_parent = os.open(tree / "child", flags)
        except OSError:
            pass
        else:
            os.close(new_parent)
            raise AssertionError("nofollow accepted a replaced symlink")
        assert identity(os.fstat(target_parent)) == identity((tree / "original").stat())
    finally:
        os.close(custody_parent)
        os.close(target_parent)

if __name__ == "__main__":
    generated = Path(__file__).parent / "🗑️generated"
    with TemporaryDirectory(prefix="parent-", dir=generated) as scratch:
        exercise(Path(scratch))
    print(json.dumps({"path_move_reaches_replaced_parent": True, "descriptor_move_stays_in_original_parent": True, "descriptor_alone_does_not_preserve_logical_path": True, "nofollow_rejects_replaced_parent": True}))
