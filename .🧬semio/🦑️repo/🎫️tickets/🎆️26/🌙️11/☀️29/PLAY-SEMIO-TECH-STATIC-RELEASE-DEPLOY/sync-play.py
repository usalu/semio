import argparse
import hashlib
import json
import os
import shutil
import subprocess
import tempfile
from html.parser import HTMLParser
from pathlib import Path, PurePosixPath
from urllib.parse import unquote, urlsplit

WITNESS = "🧾️page.json"
COHORT = "🔣️cohort.json"
DESCRIPTOR = "🔣️cdn.json"
PROTECTED = {"CNAME", ".nojekyll"}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def safe_path(value):
    require(isinstance(value, str) and value and "\\" not in value, f"Invalid path: {value!r}")
    path = PurePosixPath(value)
    require(not path.is_absolute() and all(part not in ("", ".", "..", ".git") for part in value.split("/")), f"Unsafe path: {value!r}")
    return path


def checked(root, path):
    current = root
    for part in safe_path(path).parts:
        current = current / part
        require(not current.is_symlink(), f"Symlink refused: {current}")
    return current


def git(destination, *args):
    result = subprocess.run(["repo", "tools", "exec", "--light", "git", "--", "--no-optional-locks", "-c", "core.fsmonitor=false", "-C", str(destination), *args], stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=True)
    return result.stdout


class References(HTMLParser):
    def __init__(self):
        super().__init__()
        self.urls = []

    def handle_starttag(self, tag, attrs):
        for name, value in attrs:
            if value and ((tag in ("script", "img", "source", "video", "audio", "iframe") and name == "src") or (tag == "link" and name == "href")):
                self.urls.append(value)


def export_files(export):
    descriptor = json.loads((export / DESCRIPTOR).read_bytes())
    cohort_bytes = (export / COHORT).read_bytes()
    require(descriptor.get("version") == 1 and descriptor.get("mode") == "release" and descriptor.get("cohortSha256") == digest(cohort_bytes), "Invalid release descriptor or cohort digest")
    cohort = json.loads(cohort_bytes)
    require(cohort.get("version") == 1 and cohort.get("mode") == "release", "Release cohort required")
    pages = [row for row in cohort.get("pages", []) if row.get("family") == "play"]
    families = [row for row in descriptor.get("families", []) if row.get("family") == "play"]
    require(len(pages) == len(families) == 1 and families[0].get("host") == "play.semio-tech.com" and families[0].get("directory") == "play", "Play family or host mismatch")
    root = export / "play"
    require(root.is_dir() and not root.is_symlink(), "Missing Play family")
    witness_bytes = checked(root, WITNESS).read_bytes()
    require(digest(witness_bytes) == pages[0].get("manifestSha256"), "Page witness digest mismatch")
    witness = json.loads(witness_bytes)
    require(witness.get("version") == 1 and witness.get("mode") == "release" and witness.get("family") == "play", "Invalid page witness")
    files = {}
    for row in witness.get("files", []):
        path = str(safe_path(row["path"]))
        require(path not in files and path != WITNESS, f"Duplicate path: {path}")
        data = checked(root, path).read_bytes()
        require(len(data) == row["bytes"] and digest(data) == row["sha256"], f"Digest or size mismatch: {path}")
        files[path] = data
    files[WITNESS] = witness_bytes
    require("index.html" in files, "Missing index.html")
    require(files.get("CNAME", b"").decode().strip() == "play.semio-tech.com" and files.get(".nojekyll") == b"", "Invalid hosting metadata")
    for path in files:
        if not path.endswith(".html"):
            continue
        parser = References()
        parser.feed(files[path].decode("utf-8"))
        for url in parser.urls:
            parsed = urlsplit(url)
            if parsed.scheme or parsed.netloc or not parsed.path:
                continue
            from posixpath import normpath, dirname, join
            relative = normpath(unquote(parsed.path).lstrip("/") if parsed.path.startswith("/") else join(dirname(path), unquote(parsed.path)))
            safe_path(relative)
            require(relative in files, f"Missing local HTML asset: {path}: {url}")
    return files


def plan(export, destination):
    require(destination.is_dir() and (destination / ".git").exists(), "Destination must be a Git checkout")
    require(not destination.is_symlink(), "Destination symlink refused")
    files = export_files(export)
    require(not git(destination, "status", "--porcelain=v1", "--untracked-files=no", "-z"), "Destination has tracked changes")
    tracked = {p.decode("utf-8") for p in git(destination, "ls-files", "-z").split(b"\0") if p}
    old = checked(destination, WITNESS)
    if old.exists():
        previous = json.loads(old.read_bytes())
        require(previous.get("family") == "play" and previous.get("mode") == "release", "Invalid installed page witness")
        owned = {str(safe_path(row["path"])) for row in previous["files"]} | {WITNESS}
    else:
        artifact = checked(destination, ".nx-artifact.json")
        require(artifact.is_file(), "No installed ownership witness")
        previous = json.loads(artifact.read_bytes())
        require(previous.get("owner") == "play:site", "Invalid installed artifact owner")
        owned = {str(safe_path(path)) for path in previous["files"]} | {artifact.name}
    for path in files:
        target = checked(destination, path)
        if target.exists():
            require(target.is_file(), f"Not a regular file: {path}")
            if path in PROTECTED:
                existing = target.read_bytes()
                if path == "CNAME":
                    require(existing.decode("utf-8").strip().lower().rstrip(".") == "play.semio-tech.com", "Hosting metadata differs: CNAME")
                else:
                    require(existing == files[path], f"Hosting metadata differs: {path}")
            else:
                require(path in tracked and path in owned, f"Unowned or untracked collision: {path}")
    removals = []
    for path in sorted(owned - files.keys() - PROTECTED):
        target = checked(destination, path)
        if target.exists():
            require(target.is_file() and path in tracked, f"Unsafe stale file: {path}")
            removals.append(path)
    writes = sorted(path for path, data in files.items() if not checked(destination, path).is_file() or checked(destination, path).read_bytes() != data)
    return files, writes, removals


def synchronize(export, destination, apply=False):
    files, writes, removals = plan(export, destination)
    print(f"{'APPLY' if apply else 'DRY RUN'}: {len(writes)} writes, {len(removals)} removals")
    for path in writes:
        print(f"WRITE {path}")
    for path in removals:
        print(f"REMOVE {path}")
    if not apply:
        return
    signature = {path: digest(data) for path, data in files.items()}
    del files
    files, writes_again, removals_again = plan(export, destination)
    require(signature == {path: digest(data) for path, data in files.items()} and writes == writes_again and removals == removals_again, "Inputs changed during planning")
    originals = {path: digest(checked(destination, path).read_bytes()) if checked(destination, path).is_file() else None for path in writes + removals}
    for path in writes:
        target = checked(destination, path)
        current = digest(target.read_bytes()) if target.is_file() else None
        require(current == originals[path], f"Destination changed during copy: {path}")
        target.parent.mkdir(parents=True, exist_ok=True)
        checked(destination, path)
        fd, temporary = tempfile.mkstemp(prefix=".play-sync-", dir=target.parent)
        try:
            with os.fdopen(fd, "wb") as stream:
                stream.write(files[path])
            os.replace(temporary, target)
        finally:
            if os.path.exists(temporary):
                os.unlink(temporary)
    for path in removals:
        target = checked(destination, path)
        require(target.is_file() and digest(target.read_bytes()) == originals[path], f"Destination changed during copy: {path}")
        target.unlink()
    for path, data in files.items():
        require(checked(destination, path).read_bytes() == data, f"Post-copy mismatch: {path}")
    require(all(not checked(destination, path).exists() for path in removals), "Stale files remain")
    print(f"Play family verified with {len(files)} files and {len(removals)} obsolete files removed")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="Verify and mirror the Play family; dry run unless --apply is given")
    parser.add_argument("export", type=Path)
    parser.add_argument("destination", type=Path)
    parser.add_argument("--apply", action="store_true")
    args = parser.parse_args()
    synchronize(args.export.resolve(), args.destination.absolute(), args.apply)
