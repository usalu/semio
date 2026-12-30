import argparse
import hashlib
import json
import zlib
from pathlib import Path, PurePosixPath


def verify_checkout(root, receipt, owned):
    """📦️ Require the checked-out publish tree to match its accepted inventory."""
    local_receipt = root / ".semio-site.json"
    if (
        local_receipt.is_symlink()
        or not local_receipt.is_file()
        or json.loads(local_receipt.read_text(encoding="utf-8")) != receipt
    ):
        raise ValueError("Installed Pages receipt differs from the accepted package")
    cname = root / "CNAME"
    if cname.is_symlink() or not cname.is_file() or cname.read_text(encoding="utf-8").strip() != "3d-to-2d.semio-tech.com":
        raise ValueError("Pages CNAME differs from the Shooting production domain")

    unowned = set()
    pending = [root]
    metadata = {".semio-site.json", "CNAME", "README.md"}
    while pending:
        for path in pending.pop().iterdir():
            relative = path.relative_to(root).as_posix()
            if relative == ".git":
                continue
            if path.is_symlink() or path.is_junction():
                raise ValueError(f"Redirected path in Pages checkout {relative!r}")
            if path.is_dir() and relative not in metadata:
                pending.append(path)
            elif relative not in owned and (relative not in metadata or not path.is_file()):
                unowned.add(relative)
    if unowned:
        raise ValueError(f"Unexpected Pages checkout files {sorted(unowned)!r}")


def verify_release(root, receipt_path=None, *, exact_checkout=False):
    """🔎️ Compare installed bytes with the canonical Pages publisher receipt."""
    root = root.resolve(strict=True)
    receipt_path = receipt_path or root / ".semio-site.json"
    receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
    if receipt["version"] != 1:
        raise ValueError("Unexpected Pages ownership receipt version")

    seen = set()
    total = 0
    protected = {".git", "cname", "readme.md", ".semio-site.json"}
    for record in receipt["files"]:
        path = record["path"]
        relative = PurePosixPath(path)
        if (
            not relative.parts
            or relative.is_absolute()
            or relative.as_posix() != path
            or ".." in relative.parts
            or relative.parts[0].lower() in protected
            or any(character in path for character in ("\\", ":"))
            or path in seen
        ):
            raise ValueError(f"Unexpected Pages receipt path {path!r}")

        file = root.joinpath(*relative.parts)
        if not file.is_file() or file.resolve(strict=True) != file:
            raise ValueError(f"Missing or redirected Pages file {path!r}")

        with file.open("rb") as stream:
            actual_digest = hashlib.file_digest(stream, "sha256").hexdigest()
        actual_size = file.stat().st_size
        if actual_size != record["bytes"] or actual_digest != record["sha256"]:
            raise ValueError(f"Pages file differs from its receipt {path!r}")
        seen.add(path)
        total += actual_size

    required = {".nojekyll", "index.html", "404.html"}
    if not required <= seen:
        raise ValueError(f"Missing Pages entry files {sorted(required - seen)}")
    if exact_checkout:
        verify_checkout(root, receipt, seen)
    return {"files": len(seen), "bytes": total}



def verify_shooting_core(site, expected_core):
    """🧩️ Verify the packaged Shooting Wasm against the exact built browser component."""
    root = site.resolve(strict=True)
    name = "🔌️plugin-modules/🎥️shooting/semio_hub_shooting_component.core.wasm"
    manifest = json.loads((root / "🧾️packed.json").read_text(encoding="utf-8"))
    files = [entry for entry in manifest["files"] if entry["path"] == name]
    if manifest["schema"] != "semio.web.packed-files/v1" or len(files) != 1:
        raise ValueError("Missing or repeated managed Shooting core")
    packed = files[0]
    if packed["encoding"] != "gzip" or packed["bytes"] != expected_core.stat().st_size:
        raise ValueError("Shooting core encoding or size differs from the built core")
    with expected_core.open("rb") as stream:
        wanted = hashlib.file_digest(stream, "sha256").hexdigest()
    inflater = zlib.decompressobj(31)
    actual = hashlib.sha256()
    encoded_bytes = decoded_bytes = 0
    for index, part in enumerate(packed["parts"]):
        relative = f"{name}.gz.{index:03d}"
        path = root / relative
        if part["path"] != relative or path.resolve(strict=True) != path:
            raise ValueError(f"Unmanaged Shooting core part {relative}")
        part_digest = hashlib.sha256()
        part_bytes = 0
        with path.open("rb") as stream:
            for chunk in iter(lambda: stream.read(1024 * 1024), b""):
                part_digest.update(chunk)
                part_bytes += len(chunk)
                while chunk:
                    block = inflater.decompress(chunk, 1024 * 1024)
                    actual.update(block)
                    decoded_bytes += len(block)
                    if decoded_bytes > packed["bytes"] or inflater.unused_data:
                        raise ValueError("Unexpected trailing or expanded Shooting core bytes")
                    chunk = inflater.unconsumed_tail
        if part_bytes != part["bytes"] or part_digest.hexdigest() != part["sha256"]:
            raise ValueError(f"Changed Shooting core part {relative}")
        encoded_bytes += part_bytes
    if not inflater.eof or encoded_bytes != packed["encodedBytes"] or decoded_bytes != packed["bytes"]:
        raise ValueError("Incomplete packed Shooting core")
    if actual.hexdigest() != packed["sha256"] or wanted != packed["sha256"]:
        raise ValueError("Packed Shooting core differs from the built core")
    return {"coreSha256": wanted, "coreBytes": decoded_bytes, "coreParts": len(packed["parts"])}

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="Verify an installed shooting Pages package")
    parser.add_argument("site", type=Path)
    parser.add_argument("--receipt", type=Path, help="Compare with the staged package receipt")
    parser.add_argument("--component-core", type=Path, help="Verify reconstructed Shooting Wasm against the built core")
    parser.add_argument("--exact-checkout", action="store_true", help="Require the installed receipt, CNAME, and complete checked-out inventory")
    options = parser.parse_args()
    facts = verify_release(options.site, options.receipt, exact_checkout=options.exact_checkout)
    if options.component_core:
        facts.update(verify_shooting_core(options.site, options.component_core))
    print(json.dumps(facts, sort_keys=True))
