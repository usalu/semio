"""🎨️ Pillow oracle for Lowpoly paint resampling, hex codes and the document palette. Run with the repo `.venv` Python."""

import base64
import io
import json
import random
from pathlib import Path

from PIL import Image, ImageColor

TESTS = Path(__file__).resolve().parents[7] / "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎨️texture/🧪️tests"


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


def placed(source: Image.Image, side: int) -> Image.Image:
    scale = side / max(source.size)
    source = source.resize(tuple(max(1, int(length * scale + 0.5)) for length in source.size), Image.Resampling.NEAREST)
    canvas = Image.new("RGBA", (side, side), (0, 0, 0, 0))
    canvas.paste(source, ((side - source.width) // 2, (side - source.height) // 2))
    return canvas


def encoded(image: Image.Image) -> str:
    return base64.b64encode(image.tobytes()).decode()


SWATCHES = [(0, 0, 0), (255, 255, 255), (229, 57, 53), (251, 140, 0), (253, 216, 53), (67, 160, 71), (30, 136, 229), (142, 36, 170), (121, 85, 72), (158, 158, 158)]


def document_colors(pictures: list, limit: int) -> list:
    totals: dict = {}
    for side, runs in pictures:
        image = Image.new("RGB", (side, side))
        image.putdata([color for color, count in runs for _ in range(count)])
        step = max(side // 256, 1)
        if step > 1:
            image = Image.frombytes("RGB", (side // step, side // step), b"".join(bytes(image.getpixel((x, y))) for y in range(0, side, step) for x in range(0, side, step)))
        least = max(image.width * image.height // 1024, 4)
        for count, color in image.getcolors(image.width * image.height):
            if count >= least and color not in SWATCHES:
                totals[color] = totals.get(color, 0) + count
    return [list(color) for color, _ in sorted(totals.items(), key=lambda row: (-row[1], row[0]))[:limit]]


def used_case(identifier: str, pictures: list, limit: int) -> dict:
    encoded_pictures = [{"side": side, "runs": [{"rgb": list(color), "count": count} for color, count in runs]} for side, runs in pictures]
    return {"id": identifier, "limit": limit, "pictures": encoded_pictures, "expected": document_colors(pictures, limit)}


def main() -> None:
    resample = []
    for index, (before, after) in enumerate([(16, 32), (32, 16), (64, 16), (16, 64)]):
        source = picture(before, before, index)
        for mode in ("nearest", "smooth"):
            expected = source.resize((after, after), Image.Resampling.NEAREST) if mode == "nearest" else smooth(source, after)
            resample.append({"id": f"{mode}-{before}-{after}", "from": before, "to": after, "smooth": mode == "smooth", "source": encoded(source), "expected": encoded(expected)})
    place = []
    for index, (width, height, side) in enumerate([(8, 4, 16), (48, 16, 16), (96, 32, 64), (5, 9, 64)]):
        source = picture(width, height, 20 + index)
        png = io.BytesIO()
        source.save(png, "PNG")
        place.append({"id": f"{width}x{height}-into-{side}", "width": width, "height": height, "side": side, "png": base64.b64encode(png.getvalue()).decode(), "source": encoded(source), "expected": encoded(placed(source, side)), "flattened": encoded(Image.alpha_composite(Image.new("RGBA", (side, side), (255, 255, 255, 255)), placed(source, side)))})
    target = TESTS / "📏️resample" / "🔣️.json"
    target.parent.mkdir(exist_ok=True)
    target.write_text(json.dumps({"version": 1, "resample": resample, "place": place}, indent=1) + "\n")
    colour = TESTS / "🎨️colour" / "🔣️.json"
    hexes = [{"text": text, "rgb": list(ImageColor.getrgb(text if text.startswith("#") else "#" + text))} for text in ["#FF8000", "ff8000", "#abc", "1D2B53", "#000000"]]
    refused = ["", "#", "#12", "#1234567", "red", "#ggg", "#+1+1+1", "#ää"]
    used = [
        used_case("ranked-and-rimmed", [(16, [((10, 20, 30), 100), ((0, 0, 0), 60), ((200, 100, 50), 93), ((1, 2, 3), 3)])], 10),
        used_case("summed-over-pictures", [(16, [((9, 9, 9), 40), ((8, 8, 8), 216)]), (32, [((9, 9, 9), 1000), ((7, 7, 7), 24)])], 2),
        used_case("sampled-large-side", [(512, [((40, 50, 60), 131072), ((255, 255, 255), 130560), ((70, 80, 90), 512)])], 10),
    ]
    colour.parent.mkdir(exist_ok=True)
    colour.write_text(json.dumps({"version": 1, "hex": hexes, "refusedHex": refused, "used": used}, indent=1) + "\n")


if __name__ == "__main__":
    main()
