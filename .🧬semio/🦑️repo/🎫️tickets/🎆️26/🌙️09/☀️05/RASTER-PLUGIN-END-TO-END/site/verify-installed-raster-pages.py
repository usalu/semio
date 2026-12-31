"""🧾️ Independently reread the installed Raster Pages manifest and optimized component receipt."""
import argparse
import hashlib
import json
import re
from pathlib import Path, PurePosixPath


def sha(path):
    """🔏️ Stream a file digest without materializing the release payload."""
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def require(condition, message):
    """🛡️ Reject a failed receipt check even under optimized Python."""
    if not condition:
        raise ValueError(message)


def installation_paths(root, route):
    """📐️ Include the live path and both paths used by the publication journal."""
    journal = root.with_name(root.name + ".publishing")
    return [base.joinpath(*route.parts) for base in (root, journal / "new", journal / "old")]


def require_path_budget(root, route):
    """📏️ Measure the same UTF-16 units on every host before reading a member."""
    require(
        all(len(str(path).encode("utf-16-le")) // 2 <= 256 for path in installation_paths(root, route)),
        f"Pages installation path exceeds 256 UTF-16 units: {route}",
    )


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("checkout", type=Path)
parser.add_argument("--replacement-for")
parser.add_argument("--component-source")
parser.add_argument("--wasm")
parser.add_argument("--candidate-manifest-sha256")
args = parser.parse_args()
if args.candidate_manifest_sha256 is not None and not re.fullmatch(r"[0-9a-f]{64}", args.candidate_manifest_sha256):
    parser.error("--candidate-manifest-sha256 must be a full lowercase SHA-256 digest")
root = args.checkout.resolve(strict=True)
require_path_budget(root, PurePosixPath(".static-site.json"))
journal = root.with_name(root.name + ".publishing")
for member in ("journal.json.pending", ".semio-installation"):
    require(len(str(journal / member).encode("utf-16-le")) // 2 <= 256, f"Pages journal path exceeds 256 UTF-16 units: {member}")
manifest = root / ".static-site.json"
host = (root / "CNAME").read_text(encoding="utf-8").strip()
table = json.loads(manifest.read_bytes())
digest = sha(manifest)
require(table["version"] == 1 and table["host"] == host == "image.semio-tech.com", "Pages host or manifest version differs")
require(not args.replacement_for or digest != args.replacement_for, "Pages still has its previous manifest")
require(not args.candidate_manifest_sha256 or digest == args.candidate_manifest_sha256, "Pages manifest differs from the retained candidate")
paths = set()
total = 0
for row in table["files"]:
    route = PurePosixPath(row["path"])
    require(not route.is_absolute() and ".." not in route.parts and route.as_posix() == row["path"], f"Invalid manifest path: {route}")
    require_path_budget(root, route)
    require(route not in paths, f"Duplicate manifest path: {route}")
    paths.add(route)
    live = root.joinpath(*route.parts)
    require(live.resolve(strict=True).is_relative_to(root) and not live.is_symlink(), f"Pages path escapes checkout: {route}")
    require(live.stat().st_size == row["bytes"] and sha(live) == row["sha256"], f"Pages bytes differ: {route}")
    total += row["bytes"]
module = PurePosixPath("🔌️plugin-modules/🖨️raster")
receipt_route = module / "🧾️receipt.json"
transpile_route = module / "🧾️transpile.json"
require({receipt_route, transpile_route, PurePosixPath("NOTICE.txt")} <= paths, "Pages receipt or notice missing")
receipt = json.loads((root / receipt_route).read_bytes())
transpile = json.loads((root / transpile_route).read_bytes())
require(receipt["pluginId"] == "raster" and receipt["profile"] == "release", "Raster release receipt differs")
require(transpile["optimization"] == "applied", "Raster optimization was not applied")
require(not args.wasm or receipt["wasmSha256"] == args.wasm, "Raster Wasm receipt differs")
notice = (root / "NOTICE.txt").read_text(encoding="utf-8")
require(not args.component_source or args.component_source in notice, "Raster component source missing from notice")
require(digest == sha(manifest), "Pages manifest changed during verification")
print(json.dumps({"host": host, "manifestSha256": digest, "candidateBound": args.candidate_manifest_sha256 is not None, "files": len(paths), "bytes": total, "wasmSha256": receipt["wasmSha256"]}))
