"""🖼️ One contact sheet per house from the engine look sheets: 1:50 elevation and front, 1:50 plan and axonometric at twice the size, then the 1:200 and the 1:500 elevation, every panel whole with a border, at most 1600 px wide.
python3 houses-contact.py <slug>… reads ../🗑️generated/futuristic/<slug>-<scale>-self-weight.png (row 320) and big/<slug>-50-self-weight.png (row 640), writes the houses ticket's 🗑️generated/review/futuristic/<slug>.png"""
import struct, subprocess, sys, tempfile, zlib
from pathlib import Path
import numpy as np

HERE = Path(__file__).resolve().parent
LOOKS = HERE.parent / "🗑️generated" / "futuristic"
REVIEW = next(HERE.parents[3].glob("*12/*10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY")) / "🗑️generated" / "review" / "futuristic"


def read(path):
    """📥 A PNG as an RGB array (through a BMP of `sips`, no image library here)."""
    with tempfile.TemporaryDirectory() as folder:
        bmp = Path(folder) / "a.bmp"
        subprocess.run(["sips", "-s", "format", "bmp", str(path), "--out", str(bmp)], capture_output=True, check=True)
        raw = bmp.read_bytes()
    offset, width, height, bits = struct.unpack_from("<I", raw, 10)[0], *struct.unpack_from("<ii", raw, 18), struct.unpack_from("<H", raw, 28)[0]
    channels, stride = bits // 8, (bits // 8 * width + 3) // 4 * 4
    rows = np.frombuffer(raw, np.uint8, stride * abs(height), offset).reshape(abs(height), stride)[:, :channels * width].reshape(abs(height), width, channels)
    return (rows[::-1] if height > 0 else rows)[:, :, 2::-1].copy()


def write(path, img):
    raw = b"".join(b"\0" + img[y].tobytes() for y in range(img.shape[0]))
    chunk = lambda tag, data: struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
    path.write_bytes(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", img.shape[1], img.shape[0], 8, 2, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(raw, 6)) + chunk(b"IEND", b""))


def panels(img, height):
    """🔲 The column ranges of the panels of the first row of a look sheet (title 0–18, labels 18–41, panels from 41 down)."""
    busy = (img[45:37 + height] != 255).any(axis=(0, 2))
    edges = np.flatnonzero(np.diff(np.r_[0, busy.astype(np.int8), 0]))
    return [(a, b) for a, b in zip(edges[::2], edges[1::2]) if b - a > 40]


def block(img, k, height=320, title=False, pad=16):
    """🧩 Panel k of a look sheet, whole: its label above it and a border of its own paper round it (the look tool frames a drawing with 2 mm), the sheet title on top if asked."""
    a, b = panels(img, height)[k]
    cell = img[41:41 + height, a:b]
    width = max(b - a + 2 * pad, 420 if title else 0)
    out = np.full((41 + height + 2 * pad, width, 3), 255, np.uint8)
    out[41:, :b - a + 2 * pad] = cell[3, 3]
    out[41 + pad:41 + pad + height, pad:pad + b - a] = cell
    label = img[18:41, a:min(b, a + width)]
    out[18:41, :label.shape[1]] = label
    if title: out[0:18, :420] = img[0:18, 0:420]
    return out


def row(*blocks):
    height = max(b.shape[0] for b in blocks)
    gap = np.full((height, 12, 3), 255, np.uint8)
    parts = []
    for b in blocks: parts += [np.concatenate([b, np.full((height - b.shape[0], b.shape[1], 3), 255, np.uint8)]), gap]
    return np.concatenate(parts[:-1], axis=1)


def sheet(slug):
    look = {s: read(LOOKS / f"{slug}-{s}-self-weight.png") for s in (50, 200, 500)}
    big = read(LOOKS / "big" / f"{slug}-50-self-weight.png")
    rows = [row(block(look[50], 0, title=True), block(look[50], 1)), row(block(big, 2, 640), block(big, 3, 640)), row(block(look[200], 0, title=True), block(look[500], 0, title=True))]
    width = max(r.shape[1] for r in rows)
    out = np.concatenate([np.concatenate([r, np.full((r.shape[0], width - r.shape[1], 3), 255, np.uint8)], axis=1) for r in rows])
    REVIEW.mkdir(parents=True, exist_ok=True)
    path = REVIEW / f"{slug}.png"
    write(path, out)
    if width > 1600: subprocess.run(["sips", "--resampleWidth", "1600", str(path)], capture_output=True, check=True)
    print(path, f"{min(width, 1600)} px wide")


for slug in sys.argv[1:]: sheet(slug)
