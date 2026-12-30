"""📦️ Validate a Staffage release and copy its generated files into the Pages checkout."""

from __future__ import annotations

import argparse
import filecmp
import gzip
import os
import shutil
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import unquote, urlsplit


HOST = "staffage.semio-tech.com"
REQUIRED = {".nojekyll", "CNAME", "index.html", "404.html", "manifest.webmanifest", "robots.txt", "staffage-overview.svg", "staffage-overview-phone.svg"}
GENERATED_ROOTS = REQUIRED | {"_headers", "assets", "favicon.ico", "favicon.svg", "staffage-stills", "🌐️.html", "🔖️favicon.ico", "🖼️assets", "🛡️favicon.svg"}


class Document(HTMLParser):
    def __init__(self) -> None:
        super().__init__()
        self.references: set[Path] = set()
        self.entry: Path | None = None

    def handle_starttag(self, tag: str, attributes: list[tuple[str, str | None]]) -> None:
        attrs = dict(attributes)
        name = "src" if tag == "script" else "href" if tag == "link" else ""
        if not (address := attrs.get(name)):
            return
        url = urlsplit(address)
        if url.scheme or url.netloc or not url.path:
            return
        path = Path(unquote(url.path).lstrip("/"))
        if ".." in path.parts:
            raise ValueError(f"Invalid asset path in release document: {address}")
        self.references.add(path)
        if attrs.get("id") == "staffage-entry":
            self.entry = path


def release_files(source: Path) -> set[Path]:
    files = set()
    for path in source.rglob("*"):
        relative = path.relative_to(source)
        if relative.parts[0] == ".git" or relative == Path(".semio-artifact.json") or path.name == ".DS_Store":
            continue
        if path.is_symlink() or relative.parts[0] not in GENERATED_ROOTS:
            raise ValueError(f"Unexpected release path: {relative}")
        if path.is_file():
            files.add(relative)
            if path.suffix == ".js" and b"STAFFAGE_DEFERRED:" in path.read_bytes():
                raise ValueError(f"Unresolved catalog payload: {relative}")
    if missing := REQUIRED - {str(path) for path in files}:
        raise ValueError(f"Missing release files: {sorted(missing)}")
    if (source / "CNAME").read_text(encoding="utf-8").strip() != HOST:
        raise ValueError("Unexpected Pages CNAME")
    return files


def validate(source: Path, files: set[Path]) -> None:
    for html in ("index.html", "404.html"):
        document = Document()
        content = (source / html).read_bytes()
        document.feed(content.decode("utf-8"))
        if document.entry is None or document.references - files:
            raise ValueError(f"Missing document assets in {html}: {document.references - files}")
        if html == "index.html":
            entry = (source / document.entry).read_bytes()
            print(f"HTML: {len(content):,} B ({len(gzip.compress(content, mtime=0)):,} B gzip)")
            print(f"Entry: {len(entry):,} B ({len(gzip.compress(entry, mtime=0)):,} B gzip)")
    print(f"Release: {len(files):,} files, {sum((source / file).stat().st_size for file in files):,} B")


def copy(source: Path, destination: Path, files: set[Path]) -> None:
    if not (destination / ".git").exists() or destination.name != HOST:
        raise ValueError("Destination must be the Staffage Pages checkout")
    if source.resolve() == destination.resolve():
        raise ValueError("Source and destination must be separate directories")
    if too_long := [destination / file for file in files if len(str(destination / file)) > 256]:
        raise ValueError(f"Pages file paths exceed 256 characters: {too_long}")
    existing = set()
    for root in GENERATED_ROOTS:
        path = destination / root
        children = [path] if path.is_file() or path.is_symlink() else path.rglob("*")
        for child in children:
            if child.is_symlink():
                raise ValueError(f"Unexpected link in Pages build: {child}")
            if child.is_file() and child.name != ".DS_Store":
                existing.add(child.relative_to(destination))
    for file in sorted(files, key=lambda path: (path.suffix == ".html", path)):
        target = destination / file
        if target.is_file() and filecmp.cmp(source / file, target, shallow=False):
            continue
        target.parent.mkdir(parents=True, exist_ok=True)
        temporary = target.with_name(target.name + ".staffage-copy")
        try:
            shutil.copyfile(source / file, temporary)
            os.replace(temporary, target)
        finally:
            temporary.unlink(missing_ok=True)
    if differences := [file for file in files if not filecmp.cmp(source / file, destination / file, shallow=False)]:
        raise ValueError(f"Pages checkout differs from release: {differences}")
    obsolete = existing - files
    for file in obsolete:
        (destination / file).unlink()
    print(f"Verified the Pages checkout and removed {len(obsolete):,} replaced build files")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("--copy-to", type=Path)
    args = parser.parse_args()
    files = release_files(args.source)
    validate(args.source, files)
    if args.copy_to:
        copy(args.source, args.copy_to, files)


if __name__ == "__main__":
    main()
