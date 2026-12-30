"""🔎️ Verify a pinned, unversioned WFC candidate against its installed Pages checkout."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import stat

RECEIPT = ".semio-site.json"
PROTECTED = {"CNAME", "README.md"}
REQUIRED = {"index.html", "404.html", ".nojekyll", *(name + "/index.html" for name in ("bitmap", "grid2d", "wfc2d", "grid3d", "wfc3d"))}
HEX = re.compile(r"[0-9a-f]{64}\Z")

def file_digest(path, collect=False):
    """🧾️ Hash one regular non-link file, refusing a change while it is read."""
    before = path.lstat()
    if not stat.S_ISREG(before.st_mode): raise ValueError(f"Not a regular file: {path}")
    flags = os.O_RDONLY | getattr(os, "O_BINARY", 0) | getattr(os, "O_NOFOLLOW", 0)
    fd = os.open(path, flags)
    try:
        opened = os.fstat(fd)
        if not stat.S_ISREG(opened.st_mode) or not os.path.samestat(before, opened): raise ValueError(f"File changed during open: {path}")
        digest = hashlib.sha256(); size = 0; chunks = []
        with os.fdopen(fd, "rb", closefd=False) as file:
            for chunk in iter(lambda: file.read(1024 * 1024), b""):
                size += len(chunk); digest.update(chunk)
                if collect:
                    if size > 64 * 1024 * 1024: raise ValueError(f"Receipt exceeds bound: {path}")
                    chunks.append(chunk)
        after = os.fstat(fd)
        if (opened.st_size, opened.st_mtime_ns, opened.st_ctime_ns) != (after.st_size, after.st_mtime_ns, after.st_ctime_ns): raise ValueError(f"File changed during read: {path}")
        return size, digest.hexdigest(), b"".join(chunks) if collect else None
    finally: os.close(fd)

def pairs(rows):
    """🧬️ Reject ambiguous duplicate JSON object keys."""
    result = {}
    for key, value in rows:
        if key in result: raise ValueError(f"Duplicate JSON key: {key}")
        result[key] = value
    return result

def inventory(root, files, checkout):
    """🗂️ Reject links, special files, and unexpected files or directories."""
    info = root.lstat()
    if not stat.S_ISDIR(info.st_mode): raise ValueError(f"Not a direct directory: {root}")
    expected = set(files) | {RECEIPT} | (PROTECTED if checkout else set())
    directories = {""}
    for name in expected:
        parts = name.split("/")
        directories.update("/".join(parts[:index]) for index in range(1, len(parts)))
    seen = set()
    def walk(folder, prefix):
        with os.scandir(folder) as entries:
            for entry in entries:
                relative = prefix + entry.name
                info = entry.stat(follow_symlinks=False)
                if checkout and relative == ".git":
                    if not stat.S_ISDIR(info.st_mode): raise ValueError(".git must be a directory")
                    seen.add(relative); continue
                if stat.S_ISDIR(info.st_mode):
                    if relative not in directories: raise ValueError(f"Unexpected directory: {relative}")
                    walk(Path(entry.path), relative + "/")
                elif stat.S_ISREG(info.st_mode):
                    if relative not in expected: raise ValueError(f"Unexpected file: {relative}")
                    seen.add(relative)
                else: raise ValueError(f"Link or special entry: {relative}")
    walk(root, "")
    missing = expected - seen
    if missing: raise ValueError(f"Missing files: {sorted(missing)}")
    if checkout and ".git" not in seen: raise ValueError("Missing .git directory")

def verify(candidate, checkout, receipt_pin, domain_pin, readme_pin):
    """✅️ Check the accepted bytes and complete checkout against explicit protected-file baselines."""
    for pin in (receipt_pin, domain_pin, readme_pin):
        if not HEX.fullmatch(pin): raise ValueError("Expected lowercase SHA-256 pins")
    candidate, checkout = Path(candidate), Path(checkout)
    if candidate.resolve() == checkout.resolve() or candidate.resolve() in checkout.resolve().parents or checkout.resolve() in candidate.resolve().parents: raise ValueError("Candidate and checkout must be disjoint")
    for root in (candidate, checkout):
        if not stat.S_ISDIR(root.lstat().st_mode): raise ValueError(f"Not a direct directory: {root}")
    _, digest, receipt = file_digest(candidate / RECEIPT, True)
    if digest != receipt_pin: raise ValueError("Candidate receipt pin differs")
    manifest = json.loads(receipt, object_pairs_hook=pairs)
    if not isinstance(manifest, dict) or set(manifest) != {"version", "files"} or type(manifest["version"]) is not int or manifest["version"] != 1 or not isinstance(manifest["files"], list): raise ValueError("Expected unversioned v1 receipt")
    files = {}
    for item in manifest["files"]:
        if not isinstance(item, dict) or set(item) != {"path", "bytes", "sha256"}: raise ValueError("Invalid receipt entry")
        name, size, digest = item["path"], item["bytes"], item["sha256"]
        if not isinstance(name, str) or not name or "\\" in name or any(ord(char) < 32 or ord(char) == 127 for char in name) or any(part in ("", ".", "..") for part in name.split("/")) or ":" in name or name.split("/")[0].lower() in (".git", "cname", "readme.md") or name == RECEIPT: raise ValueError(f"Unsafe receipt path: {name!r}")
        if type(size) is not int or size < 0 or not isinstance(digest, str) or not HEX.fullmatch(digest) or name in files: raise ValueError(f"Invalid or duplicate receipt entry: {name}")
        files[name] = (size, digest)
    if not REQUIRED.issubset(files): raise ValueError(f"Missing WFC routes: {sorted(REQUIRED - files.keys())}")
    inventory(candidate, files, False); inventory(checkout, files, True)
    if file_digest(checkout / RECEIPT, True)[2] != receipt: raise ValueError("Installed receipt differs from candidate")
    for name, expected in files.items():
        for root in (candidate, checkout):
            actual = file_digest(root / name)
            if actual[:2] != expected: raise ValueError(f"File differs from receipt: {root / name}")
    _, domain_digest, domain = file_digest(checkout / "CNAME", True)
    if domain_digest != domain_pin or domain.strip() != b"wfc.semio-tech.com": raise ValueError("CNAME differs from baseline or expected domain")
    if file_digest(checkout / "README.md")[1] != readme_pin: raise ValueError("README differs from baseline")
    return len(files)

def main():
    """⌨️ Verify the supplied roots without writing to either one."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--candidate", required=True, type=Path)
    parser.add_argument("--receipt-sha256", required=True)
    parser.add_argument("--checkout", required=True, type=Path)
    parser.add_argument("--cname-sha256", required=True)
    parser.add_argument("--readme-sha256", required=True)
    args = parser.parse_args()
    count = verify(args.candidate, args.checkout, args.receipt_sha256, args.cname_sha256, args.readme_sha256)
    print(f"Verified {count} pinned files, exact receipt and complete Pages tree; protected baselines match.")

if __name__ == "__main__": main()
