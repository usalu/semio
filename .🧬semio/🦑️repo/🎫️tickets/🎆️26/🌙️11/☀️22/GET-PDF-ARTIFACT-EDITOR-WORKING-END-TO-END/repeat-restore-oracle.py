"""🔎️ Compare independent MuPDF and pypdf image/text evidence across repeated Saves."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import sys
import pymupdf
from pypdf import PdfReader

def file_hash(path):
    digest = hashlib.sha256()
    with open(path, "rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()

def inspect(path):
    mupdf, pypdf = [], []
    with pymupdf.open(path) as document:
        for page in document:
            images = sorted((i["digest"].hex(), i["width"], i["height"],
                             tuple(round(value, 3) for value in i["bbox"]))
                            for i in page.get_image_info(hashes=True))
            mupdf.append({"images": images, "text": page.get_text()})
    reader = PdfReader(path, strict=True)
    for page in reader.pages:
        images = []
        def visit(resources, ancestors):
            resources = resources.get_object() if hasattr(resources, "get_object") else resources
            objects = resources.get("/XObject")
            if objects is None: return
            objects = objects.get_object()
            for reference in objects.values():
                obj = reference.get_object()
                identity = (getattr(reference, "idnum", None), getattr(reference, "generation", None))
                if obj.get("/Subtype") == "/Image":
                    images.append((int(obj["/Width"]), int(obj["/Height"]), int(obj.get("/BitsPerComponent", 0)), hashlib.sha256(obj.get_data()).hexdigest()))
                elif obj.get("/Subtype") == "/Form" and identity not in ancestors:
                    visit(obj.get("/Resources", {}), ancestors | {identity})
        visit(page.get("/Resources", {}), set())
        pypdf.append({"images": sorted(images), "text": page.extract_text()})
    if len(mupdf) != len(pypdf):
        raise ValueError("the two independent readers disagree about page count")
    return mupdf, pypdf

def main(source, *rest):
    first, second, *markers = rest
    original_m, original_p = inspect(source)
    if not any(page["images"] for page in original_m) or not any(page["images"] for page in original_p):
        raise ValueError("fixture does not exercise images in both readers")
    outputs = []
    for path in (first, second):
        current_m, current_p = inspect(path)
        if len(current_m) != len(original_m):
            raise ValueError(f"{path}: page count changed")
        for index, (before_m, after_m, before_p, after_p) in enumerate(zip(original_m, current_m, original_p, current_p), 1):
            if before_m["images"] != after_m["images"]:
                raise ValueError(f"{path}: MuPDF drawn image hashes or geometry changed on page {index}")
            if before_p["images"] != after_p["images"]:
                raise ValueError(f"{path}: pypdf decoded sample hashes changed on page {index}")
            if Counter(before_m["text"].split()) - Counter(after_m["text"].split()):
                raise ValueError(f"{path}: original MuPDF text missing on page {index}")
            if Counter(before_p["text"].split()) - Counter(after_p["text"].split()):
                raise ValueError(f"{path}: original pypdf text missing on page {index}")
        for marker in markers:
            if marker not in current_m[0]["text"] or marker not in current_p[0]["text"]:
                raise ValueError(f"{path}: {marker!r} missing in one reader")
        outputs.append({"name": Path(path).name, "sha256": file_hash(path),
                        "mupdfImageCounts": [len(page["images"]) for page in current_m],
                        "pypdfImageCounts": [len(page["images"]) for page in current_p],
                        "mupdfImageEvidenceSha256": hashlib.sha256(json.dumps([p["images"] for p in current_m], separators=(",", ":")).encode()).hexdigest(),
                        "pypdfSampleEvidenceSha256": hashlib.sha256(json.dumps([p["images"] for p in current_p], separators=(",", ":")).encode()).hexdigest()})
    print(json.dumps({"pages": len(original_m), "sourceSha256": file_hash(source),
                      "sourceMupdfImageEvidenceSha256": hashlib.sha256(json.dumps([p["images"] for p in original_m], separators=(",", ":")).encode()).hexdigest(),
                      "sourcePypdfSampleEvidenceSha256": hashlib.sha256(json.dumps([p["images"] for p in original_p], separators=(",", ":")).encode()).hexdigest(),
                      "outputs": outputs}, ensure_ascii=False))

if __name__ == "__main__":
    main(*sys.argv[1:])
