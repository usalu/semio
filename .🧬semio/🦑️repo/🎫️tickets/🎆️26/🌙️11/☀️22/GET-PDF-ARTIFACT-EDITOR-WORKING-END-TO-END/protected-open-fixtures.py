"""🔑 Author protected browser test inputs with MuPDF."""

import sys
from pathlib import Path

import pymupdf


def create(path, encryption, pages, repetitions, object_streams):
    """📄 Create visibly marked pages with the fixture-only user and owner passwords."""
    with pymupdf.open() as document:
        document.set_metadata({"title": "Protected browser fixture"})
        for index in range(pages):
            page = document.new_page()
            page.insert_text((72, 80), f"Hello protected page {index + 1}")
            for line in range(repetitions):
                page.insert_text((72 + line % 20, 92 + 8 * (line % 80)), f"Fixture content line {line}", fontsize=8)
        document.save(path, encryption=encryption, user_pw="u", owner_pw="o", use_objstms=object_streams)


if __name__ == "__main__":
    folder = Path(sys.argv[1])
    folder.mkdir(parents=True, exist_ok=True)
    create(folder / "protected-aes128.pdf", pymupdf.PDF_ENCRYPT_AES_128, 2, 0, 0)
    create(folder / "protected-aes256.pdf", pymupdf.PDF_ENCRYPT_AES_256, 16, 96, 1)
