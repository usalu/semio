"""🧫️ Writes the fixture of `sweep-experience.ts` with pymupdf: three US Letter pages with a line of text each, bookmarks, one optional-content layer, an AES-256 copy (user password `user`).

usage: experience-fixture.py <fixture directory>
"""
import pathlib
import sys

import pymupdf

folder = pathlib.Path(sys.argv[1])
folder.mkdir(parents=True, exist_ok=True)
doc = pymupdf.open()
doc.set_metadata({"title": "Experience Fixture"})
for index, body in enumerate(["Alpha body", "Beta body", "Gamma body"]):
    page = doc.new_page(width=612, height=792)
    page.insert_text((72, 92), body, fontsize=24)
    page.draw_rect(pymupdf.Rect(72, 300, 232, 400), color=(0, 0, 1), fill=(0, 0, 1))
notes = doc.add_ocg("Notes", on=True)
doc[0].insert_text((72, 140), "Layered note", fontsize=24, oc=notes)
doc.set_toc([[1, "Chapter Alpha", 1], [1, "Chapter Beta", 2], [1, "Chapter Gamma", 3]])
doc.save(str(folder / "experience.pdf"), deflate=False)
doc.save(str(folder / "experience-locked.pdf"), encryption=pymupdf.PDF_ENCRYPT_AES_256, user_pw="user", owner_pw="owner")
