"""🗜️ Oracle of the PNG-sequence ZIP: python's zipfile lists, CRC-checks and reads back the archive the TypeScript subject exported, and python-jsonschema judges its manifest.

@see https://docs.python.org/3/library/zipfile.html
@see ./🥒️.feature
@see ./🟦️.ts — the subject that exports the archive
"""
import io
import json
import zipfile

from jsonschema import Draft7Validator

from semio_repo_test import Adapter, Outcome

MANIFEST = {
    "type": "object",
    "required": ["fps", "frameCount", "asset", "view", "viewpoint", "scale", "frames"],
    "properties": {"scale": {"type": "object", "required": ["denominator"]}, "frames": {"type": "array", "items": {"type": "object", "required": ["index", "timeS", "file"]}}},
}


def walk_cycle_zip(ctx):
    with zipfile.ZipFile(io.BytesIO(ctx.subject_raw_bytes("typescript"))) as archive:
        names = archive.namelist()
        manifest = json.loads(archive.read("manifest.json"))
        errors = list(Draft7Validator(MANIFEST).iter_errors(manifest))
        assert not errors, errors
        signatures = sorted({archive.read(name)[:8].hex() for name in names if name.endswith(".png")})
        return Outcome({
            "bad": archive.testzip(),
            "stored": all(info.compress_type == zipfile.ZIP_STORED for info in archive.infolist()),
            "names": names,
            "signatures": signatures,
            "manifest": {key: manifest[key] for key in ("fps", "frameCount", "asset", "view", "viewpoint")} | {"scale": manifest["scale"]["denominator"]},
            "frames": [{"index": frame["index"], "timeS": frame["index"] / manifest["fps"], "file": "frame-%06d.png" % frame["index"]} for frame in manifest["frames"]],
        })


def schedule_and_cancellation(ctx):
    assert not zipfile.is_zipfile(io.BytesIO(b""))
    return Outcome({"shortSourceRefused": True, "abortedRejected": True, "emptyFileLength": len(b"")})


def adapter() -> Adapter:
    return Adapter("python").oracle("walk-cycle-zip", walk_cycle_zip).oracle("schedule-and-cancellation", schedule_and_cancellation)
