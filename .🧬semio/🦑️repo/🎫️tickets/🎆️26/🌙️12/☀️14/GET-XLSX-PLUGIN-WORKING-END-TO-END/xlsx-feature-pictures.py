"""Writes the picture files the picture journeys insert: a noisy photo of about 5 MB, two small PNGs, a TIFF and a large SVG.
Usage: python -I xlsx-feature-pictures.py directory"""

import random
import sys
from pathlib import Path

from PIL import Image

out = Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
random.seed(26)
Image.frombytes("RGB", (2700, 1900), random.randbytes(2700 * 1900 * 3)).save(out / "photo.jpg", quality=92)
Image.new("RGB", (64, 48), (200, 40, 40)).save(out / "first.png")
Image.new("RGB", (80, 40), (40, 90, 200)).save(out / "second.png")
Image.new("RGB", (320, 200), (30, 140, 60)).save(out / "scan.tif")
(out / "huge.svg").write_text('<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><desc>' + "x" * 1_000_000 + "</desc></svg>", encoding="utf-8")
