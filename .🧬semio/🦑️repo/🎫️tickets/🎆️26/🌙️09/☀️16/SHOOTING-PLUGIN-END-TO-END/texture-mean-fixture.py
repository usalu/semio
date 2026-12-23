"""🎨️ Writes the shared texture mean fixture: exact area weighted means of piecewise constant textures, in linear light."""
import json
import math
from pathlib import Path

root = next(parent for parent in Path(__file__).resolve().parents if (parent / "AGENTS.md").is_file())
target = next(root.glob("🧰️framework/🛍️products/💻️os/🔨️modules/*renderer/*engine/*elements/*IconRenderHost/*tests/*fixtures")) / "🎨️texture-mean" / "🔣️.json"

def linear(byte):
    channel = byte / 255
    return channel / 12.92 if channel <= 0.04045 else ((channel + 0.055) / 1.055) ** 2.4

BLACK, WHITE, RED, GREEN, BLUE, GREY = (0, 0, 0, 255), (255, 255, 255, 255), (255, 0, 0, 255), (0, 255, 0, 255), (0, 0, 255, 255), (128, 128, 128, 255)

def quad(u0, v0, u1, v1):
    return [[u0, v0, u1, v0, u1, v1], [u0, v0, u1, v1, u0, v1]]

def case(name, width, texels, triangles, mean, wrap="repeat", tolerance=1e-9):
    return {"name": name, "width": width, "height": len(texels) // width, "wrapU": wrap, "wrapV": wrap, "pixels": [byte for texel in texels for byte in texel], "triangles": triangles, "tolerance": tolerance, "mean": mean}

def supersampled(width, texels, triangles, steps=1200):
    """The mean of the texels under sample points inside the triangles, on the unit square."""
    total, count = [0.0, 0.0, 0.0], 0
    height = len(texels) // width
    for row in range(steps):
        v = (row + 0.5) / steps
        for column in range(steps):
            u = (column + 0.5) / steps
            for au, av, bu, bv, cu, cv in triangles:
                sides = [(x1 - x0) * (v - y0) - (y1 - y0) * (u - x0) for x0, y0, x1, y1 in ((au, av, bu, bv), (bu, bv, cu, cv), (cu, cv, au, av))]
                if all(side >= 0 for side in sides) or all(side <= 0 for side in sides):
                    texel = texels[int(v * height) * width + int(u * width)]
                    total = [total[axis] + linear(texel[axis]) for axis in range(3)]
                    count += 1
                    break
    return [round(value / count, 6) for value in total]

def grey(share):
    return [share, share, share]

stripes = [BLACK, WHITE]
checker = [(RED, GREEN, BLUE, GREY)[(x + 2 * y) % 4] for y in range(4) for x in range(4)]
tilted = [[0.05, 0.1, 0.93, 0.22, 0.4, 0.95]]
cases = [
    case("whole-square", 2, [RED, GREEN, BLUE, WHITE], quad(0, 0, 1, 1), grey(0.5)),
    case("linear-light", 2, [GREY, BLACK], quad(0, 0, 1, 1), grey(linear(128) / 2)),
    case("half-square", 2, stripes, [[0, 0, 1, 0, 0, 1]], grey(0.25)),
    case("covered-part-only", 4, [RED, RED, BLUE, GREEN], quad(0, 0, 0.5, 1), [1, 0, 0]),
    case("rows", 1, stripes, [[0, 0, 1, 0, 1, 1]], grey(0.25)),
    case("repeat", 2, stripes, quad(1.5, 0, 3, 1), grey(2 / 3)),
    case("clamp", 2, stripes, quad(0, 0, 1.5, 1), grey(2 / 3), "clamp"),
    case("mirror", 2, stripes, quad(1.5, 0, 3, 1), grey(1 / 3), "mirror"),
    case("palette", 4, [RED, GREEN, BLUE, WHITE], [[0.125, 0.5] * 3, [0.625, 0.5] * 3], [0.5, 0, 0.5]),
    case("cut-out", 2, [WHITE, (0, 0, 0, 0)], quad(0, 0, 1, 1), grey(1)),
    case("transparent", 1, [(255, 0, 0, 0)], quad(0, 0, 1, 1), None),
    case("reduced", 512, [BLACK] * 256 + [WHITE] * 256, quad(0, 0, 1, 1), grey(0.5)),
    case("tilted", 4, checker, tilted, supersampled(4, checker, tilted), tolerance=0.004),
]
notes = ["pixels are straight-alpha sRGB bytes, top row first; triangles are three texture coordinates each; the mean is linear red, green and blue weighted by covered area and alpha, or null when nothing opaque is covered."]
target.parent.mkdir(parents=True, exist_ok=True)
target.write_text(json.dumps({"notes": notes, "cases": cases}, ensure_ascii=False, separators=(",", ":")) + "\n", encoding="utf-8")
print(target, len(cases))
