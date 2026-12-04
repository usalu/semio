"""🔮️ pymupdf oracle for the registered real-world round trips: the saved file keeps every page, every page's images, fonts and text, the outline, the links and the page labels of the original, and adds the inserted text to page 1 only.

usage: uv run --offline --with pymupdf==1.26.7 python -I real-world-oracle.py <original.pdf> <saved.pdf> <edited title> <inserted text>
"""
import subprocess
import sys
from collections import Counter
from pathlib import Path

import pymupdf


def digest(path):
    document = pymupdf.open(path)
    pages = []
    for page in document:
        pages.append({
            "text": page.get_text("text"),
            "images": len(page.get_images(full=True)),
            "fonts": sorted(font[3] for font in page.get_fonts(full=True)),
            "links": len(page.get_links()),
            "words": len(page.get_text("words")),
        })
    return document, pages


def unchanged_render(original, saved, inserted):
    before = original.get_pixmap(alpha=False)
    after = saved.get_pixmap(alpha=False)
    if (before.irect, before.n) != (after.irect, after.n):
        return False
    left, right = before.samples_mv, after.samples_mv
    if left == right:
        return inserted is None
    if not inserted:
        return False
    old_matches = Counter(tuple(rect) for rect in original.search_for(inserted))
    added = Counter(tuple(rect) for rect in saved.search_for(inserted)) - old_matches
    if sum(added.values()) != 1:
        return False
    glyphs = pymupdf.Rect(next(iter(added))) * saved.rotation_matrix
    box = (glyphs + (-2, -2, 2, 2)).irect & after.irect
    for y in range(after.height):
        row = y * after.stride
        end = row + after.stride
        if box.y0 <= y + after.y < box.y1:
            x0 = row + (box.x0 - after.x) * after.n
            x1 = row + (box.x1 - after.x) * after.n
            if left[row:x0] != right[row:x0] or left[x1:end] != right[x1:end]:
                return False
        elif left[row:end] != right[row:end]:
            return False
    return True


def main():
    original_path, saved_path, title, inserted = sys.argv[1:5]
    original, before = digest(original_path)
    saved, after = digest(saved_path)
    checks = []
    original_bytes = Path(original_path).read_bytes()
    saved_bytes = Path(saved_path).read_bytes()
    checks.append(("incremental append", len(saved_bytes) > len(original_bytes) and saved_bytes.startswith(original_bytes), f"{len(original_bytes)} -> {len(saved_bytes)} bytes"))
    checks.append(("page count", len(before) == len(after), f"{len(before)} -> {len(after)}"))
    for index, (old, new) in enumerate(zip(before, after)):
        rendered = subprocess.run([sys.executable, __file__, "--render-page", original_path, saved_path, str(index), inserted if index == 0 else ""], capture_output=True, text=True)
        checks.append((f"page {index + 1} rendered pixels outside the insertion", rendered.returncode == 0, rendered.stderr.strip()))
        for key in ("images", "links"):
            checks.append((f"page {index + 1} {key}", old[key] == new[key], f"{old[key]} -> {new[key]}"))
        if index == 0:
            checks.append(("page 1 keeps its fonts", not (Counter(old["fonts"]) - Counter(new["fonts"])), f"{old['fonts']} -> {new['fonts']}"))
            checks.append(("page 1 keeps its text", new["text"].split()[:len(old["text"].split())] == old["text"].split(), f"{old['words']} -> {new['words']} words"))
        else:
            checks.append((f"page {index + 1} fonts", old["fonts"] == new["fonts"], f"{old['fonts']} -> {new['fonts']}"))
            checks.append((f"page {index + 1} text", old["text"] == new["text"], f"{old['words']} -> {new['words']} words"))
    drawn = after[0]["text"].count(inserted) > before[0]["text"].count(inserted)
    checks.append(("inserted text within page 1", drawn, inserted))
    checks.append(("inserted text only on page 1", all(new["text"].count(inserted) == old["text"].count(inserted) for old, new in zip(before[1:], after[1:])), inserted))
    checks.append(("title", saved.metadata.get("title") == title, saved.metadata.get("title")))
    checks.append(("outline", original.get_toc() == saved.get_toc(), f"{len(original.get_toc())} entries"))
    checks.append(("page labels", [original[i].get_label() for i in range(len(original))] == [saved[i].get_label() for i in range(len(saved))], ""))
    failed = [check for check in checks if not check[1]]
    for name, ok, detail in checks:
        if not ok:
            print(f"FAIL {name}: {detail}")
    print(f"{original_path}: {len(checks) - len(failed)} of {len(checks)} checks OK")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "--render-page":
        original, saved = pymupdf.open(sys.argv[2]), pymupdf.open(sys.argv[3])
        index = int(sys.argv[4])
        sys.exit(0 if unchanged_render(original[index], saved[index], sys.argv[5] or None) else 1)
    main()
