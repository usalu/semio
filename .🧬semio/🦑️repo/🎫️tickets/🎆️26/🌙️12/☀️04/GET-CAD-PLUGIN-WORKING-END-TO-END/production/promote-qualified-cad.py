"""🔏 Install an exact browser-qualified CAD distribution through the managed publisher."""
import argparse
from hashlib import sha256
import json
from pathlib import Path
import re
import runpy
import subprocess
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
SCHEMA = json.loads((HERE / "cad-qualification.schema.json").read_text(encoding="utf-8"))
DRIVER = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts")


def unique_object(pairs):
    result = dict(pairs)
    if len(result) != len(pairs):
        raise ValueError("Duplicate JSON field")
    return result


def read_bounded(path, maximum):
    if path.is_symlink() or not path.is_file():
        raise ValueError(f"Expected a regular receipt file: {path}")
    with path.open("rb") as file:
        data = file.read(maximum + 1)
    if len(data) > maximum:
        raise ValueError(f"Receipt exceeds its size limit: {path}")
    return data


def qualification_receipt(path):
    receipt = json.loads(read_bounded(path, 8192), object_pairs_hook=unique_object)
    if not isinstance(receipt, dict) or set(receipt) != set(SCHEMA["required"]):
        raise ValueError("Closed CAD qualification receipt required")
    for key, rule in SCHEMA["properties"].items():
        value = receipt[key]
        if "const" in rule:
            expected = rule["const"]
            if type(value) is not type(expected) or value != expected:
                raise ValueError(f"Unexpected qualification field: {key}")
        elif not isinstance(value, str) or not re.fullmatch(rule["pattern"], value):
            raise ValueError(f"Invalid qualification field: {key}")
    return receipt


def promote(qualification, stage, distribution, checkout, baseline, deployed, dry_run,
            *, native_roster, publisher=subprocess.run, verify=None):
    if any(not path.is_dir() for path in (stage, distribution, checkout)):
        raise ValueError("Expected existing stage, distribution and Pages directories")
    stage, distribution, checkout = (path.resolve() for path in (stage, distribution, checkout))
    if (stage == distribution or any(path.is_relative_to(checkout) or checkout.is_relative_to(path)
                                   for path in (stage, distribution))):
        raise ValueError("Use separate private packed stage, raw distribution and Pages directories")
    if not re.fullmatch(r"[a-f0-9]{12}", deployed):
        raise ValueError("Expected the currently deployed release ID")
    proof = qualification_receipt(qualification)
    roster = read_bounded(native_roster, 65536)
    if sha256(roster).hexdigest() != proof["nativeRosterSha256"]:
        raise ValueError("Native roster differs from CAD qualification")
    packed_path = stage / ".static-site.json"
    packed = read_bounded(packed_path, 32 * 1024 * 1024)
    if sha256(packed).hexdigest() != proof["packedReceiptSha256"]:
        raise ValueError("Packed stage differs from CAD qualification")
    verify = verify or runpy.run_path(str(HERE / "verify-cad-native-site.py"))["verify"]
    files = verify(stage, None, require_extensions=True, roster_data=roster)
    if (files["release"] != proof["release"] or files["indexSha256"] != proof["indexSha256"]
            or files["browserManifestSha256"] != proof["manifestSha256"]
            or files["core"]["sha256"] != proof["coreSha256"]
            or files["nativeRosterSha256"] != proof["nativeRosterSha256"]
            or read_bounded(packed_path, 32 * 1024 * 1024) != packed):
        raise ValueError("Stage identities differ from CAD qualification")

    generated = HERE.parent / "🗑️generated"
    with TemporaryDirectory(dir=generated, prefix="cad-p-") as scratch:
        preview = Path(scratch) / "p.json"
        with preview.open("xb") as file:
            file.write(packed)
        command = ["repo", str(DRIVER.resolve(strict=True)), "static-site", "cad",
                   str(distribution), str(checkout), "--deployed-release", deployed,
                   "--verified-preview", str(preview)]
        if baseline is not None:
            command.extend(["--baseline", str(baseline.resolve(strict=True))])
        if dry_run:
            command.append("--dry-run")
        publisher(command, check=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("qualification", "stage", "distribution", "checkout"):
        parser.add_argument(name, type=Path)
    parser.add_argument("--native-roster", type=Path, required=True)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--deployed-release", required=True)
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args()
    promote(args.qualification, args.stage, args.distribution, args.checkout,
            args.baseline, args.deployed_release, args.dry_run, native_roster=args.native_roster)
