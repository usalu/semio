"""🖼️ Verify that a saved edited PDF preserves the fixture's image occurrences and text."""

from collections import Counter
from hashlib import sha256
import contextlib
import io
import json
from pathlib import Path
import sys

import pymupdf
from pypdf import PdfReader
from pypdf.generic import ContentStream


def image_occurrences(page):
    """🔍️ Identify each drawn image by decoded pixels, dimensions, and position."""
    return Counter(
        (
            image["digest"],
            image["width"],
            image["height"],
            tuple(round(value, 3) for value in image["bbox"]),
        )
        for image in page.get_image_info(hashes=True)
    )


def drawn_samples(reader, page):
    """🧬️ Hash the decoded samples of each invoked image, including images inside forms."""
    samples = Counter()
    hashes = {}

    def visit(stream, resources, ancestors):
        if stream is None:
            return
        xobjects = resources["/XObject"] if "/XObject" in resources else {}
        for operands, opcode in ContentStream(stream, reader).operations:
            if opcode != b"Do":
                continue
            item = xobjects[operands[0]]
            identity = id(item)
            if item.get("/Subtype") == "/Form":
                if identity in ancestors or len(ancestors) >= 64:
                    raise ValueError("Cyclic or excessively nested image Form")
                own_resources = item.get("/Resources")
                visit(item, own_resources.get_object() if own_resources is not None else resources, ancestors | {identity})
            elif item.get("/Subtype") == "/Image":
                if identity not in hashes:
                    hashes[identity] = (
                        int(item["/Width"]), int(item["/Height"]), int(item.get("/BitsPerComponent", 1)),
                        sha256(item.get_data()).hexdigest(),
                    )
                samples[hashes[identity]] += 1

    visit(page.get_contents(), page["/Resources"] if "/Resources" in page else {}, set())
    return samples


def verify_pypdf(source, saved, markers):
    """📚️ Check sample bytes and text independently of the rendered-image reader."""
    original, result = PdfReader(source, strict=True), PdfReader(saved, strict=True)
    if len(original.pages) != len(result.pages):
        raise ValueError("pypdf page count changed")
    for index, (before, after) in enumerate(zip(original.pages, result.pages), 1):
        if drawn_samples(original, before) != drawn_samples(result, after):
            raise ValueError(f"pypdf drawn image samples changed on page {index}")
        text = after.extract_text()
        if Counter(before.extract_text().split()) - Counter(text.split()):
            raise ValueError(f"pypdf original text is missing on page {index}")
        if index == 1 and (missing := [marker for marker in markers if marker not in text]):
            raise ValueError(f"pypdf edits missing from the first page: {missing}")


def main(source, saved, *markers):
    """📄️ Compare every page and check the new text in the first page."""
    with pymupdf.open(source) as original, pymupdf.open(saved) as result:
        if len(result) != len(original):
            raise ValueError(f"Page count changed from {len(original)} to {len(result)}")
        for index, (before, after) in enumerate(zip(original, result), 1):
            if image_occurrences(before) != image_occurrences(after):
                raise ValueError(f"Drawn images changed on page {index}")
            original_words = Counter(word[4] for word in before.get_text("words"))
            saved_words = Counter(word[4] for word in after.get_text("words"))
            if original_words - saved_words:
                raise ValueError(f"Original text is missing on page {index}")
        page_text = result[0].get_text()
        if missing := [marker for marker in markers if marker not in page_text]:
            raise ValueError(f"Edits missing from the first page: {missing}")
        page_count = len(result)
    verify_pypdf(source, saved, markers)
    print(page_count, "pages with original image pixels, positions and text verified by MuPDF and pypdf")


def file_digest(path):
    """🔐️ Hash the whole file incrementally."""
    digest = sha256()
    with open(path, 'rb') as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b''):
            digest.update(chunk)
    return digest.hexdigest()


def structured(size, source, saved):
    """🧾️ Prove the exact generated input samples and both saved edit markers."""
    spec = json.loads((Path(__file__).parent / 'reload-large-evidence-spec.json').read_text())
    expected = spec['fixtures'].get(size)
    if expected is None:
        raise ValueError('unsupported fixture size')
    source_path, saved_path = Path(source), Path(saved)
    source_bytes, saved_bytes = source_path.stat().st_size, saved_path.stat().st_size
    if source_path.name != f'reload-{size}.pdf' or not expected['minBytes'] <= source_bytes <= expected['maxBytes']:
        raise ValueError('fixture name or size mismatch')
    reader = PdfReader(str(source_path), strict=True)
    if len(reader.pages) != 1:
        raise ValueError('fixture page count mismatch')
    samples = drawn_samples(reader, reader.pages[0])
    expanded = sorted(key[3] for key, count in samples.items() for _ in range(count))
    digest = sha256(('\n'.join(expanded) + '\n').encode()).hexdigest()
    if len(expanded) != expected['images'] or digest != expected['sampleSha256']:
        raise ValueError('fixture image sample identity mismatch')
    if f'Reload {size}' not in reader.pages[0].extract_text():
        raise ValueError('fixture source marker missing')
    with contextlib.redirect_stdout(io.StringIO()):
        main(str(source_path), str(saved_path), 'Edit one', 'Edit two')
    return {'schema': spec['schema'], 'fixture': size, 'markers': ['Edit one', 'Edit two'],
            'source': {'bytes': source_bytes, 'sha256': file_digest(source_path), 'pages': 1, 'images': len(expanded), 'sampleSha256': digest},
            'saved': {'bytes': saved_bytes, 'sha256': file_digest(saved_path), 'pages': 1},
            'readers': ['pymupdf', 'pypdf']}


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == '--json':
        print(json.dumps(structured(*sys.argv[2:]), separators=(',', ':')))
    else:
        main(*sys.argv[1:])
