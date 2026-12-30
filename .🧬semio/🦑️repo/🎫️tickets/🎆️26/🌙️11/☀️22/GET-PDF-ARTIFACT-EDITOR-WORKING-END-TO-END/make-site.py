"""🌐️ Install an audited static distribution into a GitHub Pages checkout."""
import argparse
import hashlib
import json
import os
import re
import shutil
from html.parser import HTMLParser
from pathlib import Path, PurePosixPath
from tempfile import mkdtemp
from unicodedata import normalize
from urllib.parse import unquote, urlsplit

MANIFEST = ".semio-pdf-pages.json"
RESERVED = {".git", ".gitattributes", ".github", "README.md", MANIFEST}
RESERVED_CASEFOLDED = {name.casefold() for name in RESERVED}
GENERATED = {"index.html", "404.html", "CNAME", ".nojekyll"}
IGNORED = GENERATED | {"🌐️.html"}
BUILD_RECORDS = {"🧾️sources.json", ".semio-pdf-site"}
WINDOWS_DEVICE = re.compile(r"(?:CON|PRN|AUX|NUL|CONIN\$|CONOUT\$|(?:COM|LPT)[1-9¹²³])", re.IGNORECASE)
FILE_LIMIT = 100 * 1024 * 1024
SITE_LIMIT = 1024 * 1024 * 1024
RETAINED = "retained:"
HASHED_BUNDLE = re.compile(r"🧶️bundles/(?:[^/]+/)*[^/]+-[A-Za-z0-9_-]{8}\.[a-z0-9]+")


class LocalLinks(HTMLParser):
    """🔗️ Collect local paths referenced directly by the entry page."""

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.paths = set()

    def handle_starttag(self, tag, attrs):
        for key, value in attrs:
            if key in {"href", "src"} and value:
                url = urlsplit(value)
                if not url.scheme and not url.netloc and url.path:
                    path = unquote(url.path).removeprefix("/")
                    self.paths.add(path.removeprefix("./"))


def managed_path(root, name):
    """📍️ Resolve a portable relative path under a physical site directory."""
    path = PurePosixPath(name)
    if path.is_absolute() or not path.parts or path.as_posix() != name or path.parts[0].casefold() in RESERVED_CASEFOLDED:
        raise ValueError(f"unmanaged path: {name}")
    current = root
    for part in path.parts:
        device = WINDOWS_DEVICE.fullmatch(part.partition(".")[0].rstrip(" "))
        if device or len(part.encode("utf-8")) > 255 or part == ".." or re.search(r'[<>:"\\|?*\x00-\x1f]', part) or part.endswith((".", " ")):
            raise ValueError(f"invalid site path: {name}")
        current /= part
        if current.is_symlink() or len(str(current).encode("utf-16-le")) > 512:
            raise ValueError(f"unsafe or oversized site path: {name}")
    return current


def planned_destinations(root, names):
    """🗂️ Check case and canonical Unicode collisions along every output path."""
    prefixes, destinations = {}, {}
    for name in sorted(names):
        destinations[name] = managed_path(root, name)
        prefix, folded = (), ()
        for part in PurePosixPath(name).parts:
            prefix += (part,)
            folded += (normalize("NFC", part.casefold()),)
            previous = prefixes.setdefault(folded, prefix)
            if previous != prefix:
                raise ValueError(f"colliding site paths: {'/'.join(previous)} and {'/'.join(prefix)}")
    return destinations


def fingerprint(path):
    """🧬️ Digest a regular file without reading its contents into memory."""
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def read_manifest(target):
    """📜️ Read the released files, the bundles retained from the release before, and the fingerprint of the manifest."""
    manifest = target / MANIFEST
    if manifest.is_symlink():
        raise ValueError("the deployment manifest is a symbolic link")
    if not manifest.exists():
        return {}, {}, None
    encoded = manifest.read_bytes()
    previous = json.loads(encoded.decode("utf-8"))
    if not isinstance(previous, dict) or any(
        not isinstance(value, str) or not re.fullmatch(f"(?:{RETAINED})?[a-f0-9]{{64}}", value)
        or value.startswith(RETAINED) and not HASHED_BUNDLE.fullmatch(name)
        for name, value in previous.items()
    ):
        raise ValueError("invalid deployment manifest")
    released = {name: value for name, value in previous.items() if not value.startswith(RETAINED)}
    kept = {name: value.removeprefix(RETAINED) for name, value in previous.items() if value.startswith(RETAINED)}
    return released, kept, hashlib.sha256(encoded).hexdigest()


def retained_bundles(released, kept, wanted):
    """🛟️ Keep the hashed bundles of exactly one earlier release, so that an entry page cached before the deployment still loads;
    publishing the same release again keeps the same ones. @see https://docs.github.com/en/pages/getting-started-with-github-pages"""
    republished = {**released, "CNAME": None} == {**wanted, "CNAME": None}
    return {name: digest for name, digest in (kept if republished else released).items()
            if name not in wanted and HASHED_BUNDLE.fullmatch(name)}


def verify_source_inventory(source, seal, files):
    """🧾️ Match the source assets against the exact release receipt before installation."""
    if (not isinstance(seal, dict) or seal.get("schema") != "semio.pdf.pages-static-site/v1"
            or seal.get("site") != source.name or not re.fullmatch(r"[a-f0-9]{64}", str(seal.get("captureSha256")))):
        raise ValueError("invalid static site seal")
    hashes = {path: fingerprint(path) for path in files}
    inventory = sorted([normalize("NFC", path.relative_to(source).as_posix()), path.stat().st_size, digest]
                       for path, digest in hashes.items())
    digest = hashlib.sha256(json.dumps(inventory, ensure_ascii=False, separators=(",", ":")).encode()).hexdigest()
    if (digest != seal.get("sha256") or len(inventory) != seal.get("files")
            or sum(size for _, size, _ in inventory) != seal.get("bytes")):
        raise ValueError("static asset inventory changed after sealing")
    return hashes


def plan(source, target, host, seal=None):
    """🗺️ Verify the entire handoff before changing the checkout."""
    if not source.is_dir() or not (target / ".git").is_dir():
        raise ValueError("expected a distribution directory and a Pages checkout")
    if source == target or source in target.parents or target in source.parents:
        raise ValueError("the distribution and Pages checkout must be disjoint")
    if not re.fullmatch(r"[a-z0-9-]+(?:\.[a-z0-9-]+)+", host):
        raise ValueError(f"invalid Pages host: {host}")

    entries = [source / name for name in ("index.html", "🌐️.html") if (source / name).is_file()]
    if not entries or any(path.is_symlink() for path in entries) or len({fingerprint(path) for path in entries}) != 1:
        raise ValueError("expected a single static entry page")

    artifacts = {}
    files = []
    for path in sorted(source.rglob("*")):
        name = path.relative_to(source).as_posix()
        if path.is_symlink():
            raise ValueError(f"distribution contains a symbolic link: {name}")
        if path.is_dir():
            continue
        if not path.is_file() or path.suffix == ".map":
            raise ValueError(f"invalid distribution artifact: {name}")
        files.append(path)
        if name not in IGNORED and path.name not in BUILD_RECORDS:
            artifacts[name] = path

    artifacts.update({"index.html": entries[0], "404.html": entries[0]})
    inline = {"CNAME": (host + "\n").encode(), ".nojekyll": b""}
    sizes = {name: path.stat().st_size for name, path in artifacts.items()}
    sizes.update({name: len(data) for name, data in inline.items()})
    for name, size in sizes.items():
        if size > FILE_LIMIT:
            raise ValueError(f"file exceeds the Pages size budget: {name}")

    links = LocalLinks()
    links.feed(entries[0].read_text(encoding="utf-8"))
    missing = links.paths - artifacts.keys()
    if missing:
        raise ValueError("linked but missing: " + ", ".join(sorted(missing)))

    release_hashes = verify_source_inventory(source, seal, files) if seal is not None else None
    wanted = {name: release_hashes[path] if release_hashes is not None else fingerprint(path) for name, path in artifacts.items()}
    wanted.update({name: hashlib.sha256(data).hexdigest() for name, data in inline.items()})
    released, kept, old_manifest = read_manifest(target)
    previous = {**kept, **released}
    retained = retained_bundles(released, kept, wanted)
    destinations = planned_destinations(target, wanted.keys() | previous.keys())
    changed, obsolete, originals = [], [], {}
    for name, path in destinations.items():
        if any(parent.exists() and not parent.is_dir() for parent in path.parents):
            raise ValueError(f"site path has a non-directory parent: {name}")
        if path.exists() and not path.is_file():
            raise ValueError(f"site path conflicts with a directory: {name}")
        current = fingerprint(path) if path.exists() else None
        originals[name] = current
        if name in retained:
            if current is None:
                del retained[name]
            elif current != retained[name]:
                raise ValueError(f"checkout contains a local file or edit: {name}")
            else:
                sizes[name] = path.stat().st_size
            continue
        if name == "CNAME" and current is not None and current != wanted[name]:
            canonical = inline[name]
            with path.open("rb") as stream:
                existing = stream.read(len(canonical) + 2)
            if existing in (canonical[:-1], canonical[:-1] + b"\r\n"):
                if hashlib.sha256(existing).hexdigest() != current:
                    raise ValueError(f"checkout changed during installation: {name}")
                inline[name] = existing
                sizes[name] = len(existing)
                wanted[name] = current
        if current == wanted.get(name):
            continue
        if current is not None and current != previous.get(name):
            raise ValueError(f"checkout contains a local file or edit: {name}")
        (changed if name in wanted else obsolete).append(name)
    if sum(sizes.values()) > SITE_LIMIT:
        raise ValueError("distribution exceeds the Pages size budget")
    return artifacts, inline, sizes, wanted, changed, obsolete, originals, old_manifest, retained


def unchanged_destination(target, name, original):
    """🔎️ Confirm that the checkout still grants authority over a destination."""
    path = managed_path(target, name)
    if path.exists() and not path.is_file():
        raise ValueError(f"checkout replaced {name}")
    current = fingerprint(path) if path.exists() else None
    if current != original:
        raise ValueError(f"checkout changed during installation: {name}")
    return path


def create_parents(path, target, created):
    """🪜️ Record new site directories for rollback."""
    missing = []
    parent = path.parent
    while parent != target and not parent.exists():
        missing.append(parent)
        parent = parent.parent
    for parent in reversed(missing):
        parent.mkdir()
        created.append(parent)


def rollback(target, applied, created, originals):
    """↩️ Undo completed operations while preserving concurrent checkout edits."""
    conflicts = []
    for name, installed, backup in reversed(applied):
        try:
            path = unchanged_destination(target, name, installed)
            if backup is not None:
                if fingerprint(backup) != originals[name]:
                    raise ValueError(f"original asset changed through an open file: {name}")
                os.replace(backup, path)
            else:
                path.unlink()
        except (OSError, ValueError) as error:
            conflicts.append(f"{name}: {error}")
    for parent in reversed(created):
        try:
            if parent.is_dir() and not parent.is_symlink() and not any(parent.iterdir()):
                parent.rmdir()
        except OSError as error:
            conflicts.append(str(error))
    return conflicts


def unchanged_manifest(manifest, original):
    """🧾️ Require the same deployment receipt before committing the new inventory."""
    if manifest.is_symlink() or (manifest.exists() and not manifest.is_file()):
        raise ValueError("the deployment manifest changed during installation")
    current = fingerprint(manifest) if manifest.exists() else None
    if current != original:
        raise ValueError("the deployment manifest changed during installation")


def install(target, artifacts, inline, wanted, changed, obsolete, originals, old_manifest, retained):
    """🔁️ Stage complete files and restore the previous inventory after a failed write."""
    generated = Path(__file__).parent / "🗑️generated"
    if generated.is_symlink() or generated.stat().st_dev != target.stat().st_dev:
        raise ValueError("the ticket output and Pages checkout must share one filesystem")
    manifest = target / MANIFEST
    directory = Path(mkdtemp(prefix="pages-", dir=generated))
    preserve = False
    try:
        replacement = {}
        for index, name in enumerate(sorted(changed, key=lambda name: (name in GENERATED, name))):
            staged = directory / str(index)
            if name in inline:
                staged.write_bytes(inline[name])
            else:
                shutil.copyfile(artifacts[name], staged)
            if fingerprint(staged) != wanted[name]:
                raise ValueError(f"distribution changed during installation: {name}")
            replacement[name] = staged
        receipt = directory / "manifest"
        recorded = {**wanted, **{name: RETAINED + digest for name, digest in retained.items()}}
        receipt.write_text(json.dumps(recorded, ensure_ascii=False, indent=2, sort_keys=True) + "\n", encoding="utf-8")
        backups = {}
        for name in sorted(set(changed) | set(obsolete)):
            if originals[name] is not None:
                path = directory / "original" / name
                path.parent.mkdir(parents=True, exist_ok=True)
                os.link(managed_path(target, name), path)
                if fingerprint(path) != originals[name]:
                    raise ValueError(f"checkout changed during installation: {name}")
                backups[name] = path

        unchanged_manifest(manifest, old_manifest)
        for name, original in originals.items():
            unchanged_destination(target, name, original)

        applied, created = [], []
        try:
            for name, staged in replacement.items():
                path = unchanged_destination(target, name, originals[name])
                create_parents(path, target, created)
                os.replace(staged, path)
                applied.append((name, wanted[name], backups.get(name)))
            for name in obsolete:
                unchanged_destination(target, name, originals[name]).unlink()
                applied.append((name, None, backups[name]))
            unchanged_manifest(manifest, old_manifest)
            if old_manifest != fingerprint(receipt):
                os.replace(receipt, manifest)
        except (OSError, ValueError) as error:
            conflicts = rollback(target, applied, created, originals)
            if conflicts:
                preserve = True
                raise OSError(f"{error}. Recovery retained at {directory}: {'; '.join(conflicts)}") from error
            raise
    finally:
        if not preserve:
            shutil.rmtree(directory)


def main():
    """📦️ Preview or install the handoff, preserving unowned checkout files."""
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("distribution", type=Path)
    args.add_argument("checkout", type=Path)
    args.add_argument("host", nargs="?", default="pdf.semio-tech.com")
    args.add_argument("--dry-run", action="store_true")
    args.add_argument("--site-seal", type=Path)
    options = args.parse_args()
    target = options.checkout.resolve()
    try:
        seal = None
        if options.site_seal:
            seal = json.loads(options.site_seal.read_text(encoding="utf-8"))
            if not isinstance(seal, dict):
                raise ValueError("invalid static site seal")
        artifacts, inline, sizes, wanted, changed, obsolete, originals, old_manifest, retained = plan(
            options.distribution.resolve(), target, options.host, seal
        )
        if not options.dry_run:
            install(target, artifacts, inline, wanted, changed, obsolete, originals, old_manifest, retained)
    except (OSError, ValueError) as error:
        args.exit(1, f"REFUSED: {error}\n")
    print(json.dumps({
        "files": len(wanted),
        "bytes": sum(sizes.values()),
        "updated": len(changed),
        "removed": len(obsolete),
        "retained": len(retained),
        "dryRun": options.dry_run,
    }))


if __name__ == "__main__":
    main()
