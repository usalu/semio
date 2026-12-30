"""📐️ Verify every media and crop box in the exported PDF with two readers."""
import hashlib
import io
import json
import sys
from pathlib import Path

import pymupdf
from pypdf import PdfReader

CASE = json.loads(Path(__file__).with_name("pdf-crop-document-cases.json").read_text(encoding="utf-8"))


def close(left, right, tolerance):
    return len(left) == len(right) == 4 and all(abs(a - b) <= tolerance for a, b in zip(left, right))


def crop_document(data, mode):
    if mode not in {"cropped", "reset"}:
        raise ValueError(f"unknown crop check mode {mode}")
    pymedia, pycrop, mumedia, mucrop = [], [], [], []
    parsed = PdfReader(io.BytesIO(data))
    with pymupdf.open(stream=data, filetype="pdf") as viewed:
        if len(parsed.pages) != viewed.page_count or viewed.page_count != CASE["pages"]:
            raise ValueError("two readers must agree on the complete fixture page count")
        for index, (first, second) in enumerate(zip(parsed.pages, viewed), 1):
            media, crop = first.mediabox, first.cropbox
            height = float(media.top)
            pymedia.append([float(number) for number in media])
            pycrop.append([float(crop.left), height - float(crop.top), float(crop.right), height - float(crop.bottom)])
            mumedia.append(list(second.mediabox))
            mucrop.append(list(second.cropbox))
            changed = mode == "cropped" and index == 1
            expected = CASE["crop"] if changed else CASE["media"]
            tolerance = CASE["pointerTolerance"] if changed else CASE["exactTolerance"]
            if not all(close(box, CASE["media"], CASE["exactTolerance"]) for box in (pymedia[-1], mumedia[-1])):
                raise ValueError(f"page {index} media box changed")
            if not all(close(box, expected, tolerance) for box in (pycrop[-1], mucrop[-1])):
                raise ValueError(f"page {index} crop box did not match {mode}")
            if not close(pycrop[-1], mucrop[-1], CASE["exactTolerance"]):
                raise ValueError(f"page {index} readers disagree on the crop box")
    return {
        "mode": mode, "pages": CASE["pages"], "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest(),
        "readers": [
            {"name": "pypdf", "media": pymedia, "crop": pycrop},
            {"name": "PyMuPDF", "media": mumedia, "crop": mucrop},
        ],
    }


if __name__ == "__main__":
    path, mode = sys.argv[1:]
    print(json.dumps(crop_document(Path(path).read_bytes(), mode), separators=(",", ":"), allow_nan=False))
