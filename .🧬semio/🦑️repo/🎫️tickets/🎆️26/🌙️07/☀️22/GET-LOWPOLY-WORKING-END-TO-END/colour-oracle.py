"""🎨️ Pillow oracle for Lowpoly paint resampling, picture placement and PNG content. Run with the repo `.venv` Python."""

import base64
import io
import json
import random
from pathlib import Path

from PIL import Image, ImageColor

GOLDEN = Path(__file__).resolve().parents[7] / "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎨️texture/🧪️tests/📏️resample/🔣️.json"


def picture(width: int, height: int, seed: int) -> Image.Image:
    chooser = random.Random(seed)
    data = bytes(chooser.choice((0, 37, 128, 200, 255)) if channel < 3 else chooser.choice((0, 90, 255, 255)) for _ in range(width * height) for channel in range(4))
    clean = bytearray(data)
    for at in range(0, len(clean), 4):
        if clean[at + 3] == 0:
            clean[at : at + 3] = b"\0\0\0"
    return Image.frombytes("RGBA", (width, height), bytes(clean))


def smooth(source: Image.Image, side: int) -> Image.Image:
    held = source.convert("RGBa")
    out = held.reduce(source.width // side) if side < source.width else held.resize((side, side), Image.Resampling.BILINEAR)
    return out.convert("RGBA")


def placed(source: Image.Image, side: int, fit: bool) -> Image.Image:
    if fit:
        scale = side / max(source.size)
        source = source.resize(tuple(max(1, int(length * scale + 0.5)) for length in source.size), Image.Resampling.NEAREST)
    canvas = Image.new("RGBA", (side, side), (0, 0, 0, 0))
    canvas.paste(source, ((side - source.width) // 2, (side - source.height) // 2))
    return canvas


def encoded(image: Image.Image) -> str:
    return base64.b64encode(image.tobytes()).decode()


def main() -> None:
    resample = []
    for index, (before, after) in enumerate([(16, 32), (32, 16), (64, 16), (16, 64)]):
        source = picture(before, before, index)
        for mode in ("nearest", "smooth"):
            expected = source.resize((after, after), Image.Resampling.NEAREST) if mode == "nearest" else smooth(source, after)
            resample.append({"id": f"{mode}-{before}-{after}", "from": before, "to": after, "smooth": mode == "smooth", "source": encoded(source), "expected": encoded(expected)})
    place = []
    for index, (width, height, side, fit) in enumerate([(8, 4, 16, True), (48, 16, 16, True), (40, 12, 16, False), (5, 9, 16, False)]):
        source = picture(width, height, 20 + index)
        png = io.BytesIO()
        source.save(png, "PNG")
        place.append({"id": f"{'fit' if fit else 'crop'}-{width}x{height}", "width": width, "height": height, "side": side, "fit": fit, "png": base64.b64encode(png.getvalue()).decode(), "source": encoded(source), "expected": encoded(placed(source, side, fit))})
    hexes = [{"text": text, "rgb": list(ImageColor.getrgb(text if text.startswith("#") else "#" + text))} for text in ["#FF8000", "ff8000", "#abc", "1D2B53", "#000000"]]
    refused = ["", "#12", "#1234567", "red", "#ggg"]
    palettes = [{"text": "#FF0000, 00ff00;\n#f00 #0000ff", "colors": ["#ff0000", "#00ff00", "#0000ff"], "refused": None}, {"text": "#111 nope #222", "colors": None, "refused": "nope"}, {"text": "  ,; ", "colors": None, "refused": ""}]
    GOLDEN.parent.mkdir(exist_ok=True)
    GOLDEN.write_text(json.dumps({"version": 1, "resample": resample, "place": place, "hex": hexes, "refusedHex": refused, "palettes": palettes}, indent=1) + "\n")


if __name__ == "__main__":
    main()
