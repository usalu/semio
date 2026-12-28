import json
import os
import re
import sys
import zlib
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import unquote, urlsplit


class LocalLinks(HTMLParser):
    def __init__(self):
        super().__init__()
        self.links = []

    def handle_starttag(self, tag, attrs):
        for name, value in attrs:
            if name in ("src", "href") and value:
                url = urlsplit(value)
                if not url.scheme and not url.netloc and url.path:
                    self.links.append(unquote(url.path))


root = Path(sys.argv[1]).resolve(strict=True)


def published_file(root, name):
    path = (root / name.lstrip("/")).resolve(strict=True)
    if not path.is_relative_to(root) or not path.is_file():
        raise ValueError(f"Invalid publication path {name}")
    return path


def validate_html(root):
    parser = LocalLinks()
    for name in ("index.html", "404.html"):
        parser.feed(published_file(root, name).read_text(encoding="utf-8"))
    for link in parser.links:
        published_file(root, link)
    return len(parser.links)


def decoded_core_bytes(files):
    stream = zlib.decompressobj(wbits=31)
    magic = b""
    size = 0
    for file in files:
        with file.open("rb") as source:
            for block in iter(lambda: source.read(64 * 1024), b""):
                decoded = stream.decompress(block)
                size += len(decoded)
                if len(magic) < 8:
                    magic = (magic + decoded)[:8]
                if stream.unused_data:
                    raise ValueError(f"Packed core has unexpected trailing data for {file}")
    if not stream.eof or magic != b"\x00asm\x01\x00\x00\x00":
        raise ValueError(f"Packed core does not decode to a complete WebAssembly stream for {files}")
    return size


def validate_cores(root):
    for file in root.rglob("*.wasm"):
        if ".git" not in file.parts and re.search(r"\.core\d*\.wasm$", file.name):
            raise ValueError(f"Uncompressed component core {file}")
    encoded = sorted(file for file in root.rglob("*.wasm.gz.bin") if ".git" not in file.parts)
    sizes = [decoded_core_bytes([file]) for file in encoded]
    index = root / "packed-cores.json"
    if not index.is_file():
        if not encoded:
            raise ValueError("The Process publication contains no compressed component cores")
        return len(encoded), sum(file.stat().st_size for file in encoded), max(sizes)
    cores = json.loads(index.read_text(encoding="utf-8"))["cores"]
    parts = set(encoded)
    for core in cores:
        path = published_file(root, core["index"])
        manifest = json.loads(path.read_text(encoding="utf-8"))
        if manifest["parts"] != core["parts"]:
            raise ValueError(f"Packed core index differs from {path}")
        if manifest["encoding"] != "gzip":
            raise ValueError(f"Unsupported packed core encoding for {path}")
        files = []
        for part in core["parts"]:
            file = published_file(path.parent, part["file"])
            if file.stat().st_size != part["bytes"]:
                raise ValueError(f"Packed core length differs for {file}")
            files.append(file)
        sizes.append(decoded_core_bytes(files))
        parts.update(files)
    return len(cores) + len(encoded), sum(file.stat().st_size for file in parts), max(sizes)


def validate_budget(root):
    bytes_total = 0
    for folder, directories, files in os.walk(root):
        directories[:] = [name for name in directories if name != ".git"]
        for name in directories:
            path = Path(folder) / name
            if path.is_symlink() or len(os.fsencode(path)) > 256:
                raise ValueError(f"Unpublishable directory {path}")
        for name in files:
            path = Path(folder) / name
            if path.is_symlink() or len(os.fsencode(path)) > 256:
                raise ValueError(f"Unpublishable path {path}")
            size = path.stat().st_size
            if size > 100 * 1024 * 1024:
                raise ValueError(f"GitHub cannot accept {path} ({size} bytes)")
            bytes_total += size
    if bytes_total > 1_000_000_000:
        raise ValueError(f"Site exceeds GitHub Pages' 1 GB limit ({bytes_total} bytes)")
    return bytes_total


references = validate_html(root)
cores, bytes_total, largest = validate_cores(root)
published = validate_budget(root)
print(f"{references} HTML references, {cores} packed cores, {bytes_total} distinct packed core bytes, {largest} bytes largest decoded core, {published} bytes published")
