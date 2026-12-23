"""Independent oracle of the lowpoly paint kernel: Pillow ImageChops blends, NumPy alpha and brush math."""
import json, pathlib, sys
import numpy as np
from PIL import Image, ImageChops

root = pathlib.Path(__file__).resolve().parents[7]
texture = root / "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎨️texture/🧪️tests"

def round_byte(value):
    return np.clip(np.floor(value * 255.0 + 0.5), 0, 255)

def chops(mode, under, top):
    a = Image.fromarray(under.astype(np.uint8), "RGB"); b = Image.fromarray(top.astype(np.uint8), "RGB")
    op = {"normal": lambda: b, "multiply": lambda: ImageChops.multiply(a, b), "screen": lambda: ImageChops.screen(a, b),
          "overlay": lambda: ImageChops.overlay(a, b), "add": lambda: ImageChops.add(a, b),
          "darken": lambda: ImageChops.darker(a, b), "lighten": lambda: ImageChops.lighter(a, b)}[mode]
    return np.asarray(op(), dtype=np.float64)

def composite(side, sheets):
    under = np.full((side, side, 3), 255.0)
    for sheet in sheets:
        pixels = np.array(sheet["pixels"], dtype=np.float64).reshape(side, side, 4)
        alpha = pixels[..., 3:] / 255.0 * sheet["opacity"]
        mixed = chops(sheet["blend"], np.floor(under + 0.5), pixels[..., :3])
        under = under + alpha * (mixed - under)
    out = np.concatenate([np.floor(under + 0.5), np.full((side, side, 1), 255.0)], axis=2)
    return out.astype(int).flatten().tolist()

def stroke(side, pixels, brush):
    held = np.array(pixels, dtype=np.float64).reshape(side, side, 4) / 255.0
    radius = min(max(brush["radius"], 0.5), side); hard = brush["hardness"]
    pixel = lambda u, v: np.array([np.floor(u * (side - 1) + 0.5), np.floor((1 - v) * (side - 1) + 0.5)])
    centres = []
    step = max(brush["spacing"] * 2 * brush["radius"], 1.0)
    for u, v in brush["points"]:
        at = pixel(u, v)
        if centres:
            start = centres[-1]; distance = float(np.hypot(*(at - start)))
            if distance <= side / 4:
                count = int(np.ceil(distance / step))
                centres += [np.floor(start + (at - start) * (i / count) + 0.5) for i in range(1, count)]
        centres.append(at)
    ys, xs = np.mgrid[0:side, 0:side]
    coverage = np.zeros((side, side))
    for cx, cy in centres:
        dx, dy = xs - cx, ys - cy
        if brush["square"]:
            width = max(int(np.floor(2 * radius + 0.5)), 1)
            low, high = -((width - 1) // 2), width // 2
            amount = ((dx >= low) & (dx <= high) & (dy >= low) & (dy <= high)).astype(float)
        else:
            t = np.hypot(dx, dy) / radius
            ramp = np.zeros_like(t) if hard >= 1 else (1 - t) / (1 - hard)
            amount = np.where(t >= 1, 0.0, np.where(t <= hard, 1.0, ramp))
        coverage = np.maximum(coverage, amount)
    amount = (coverage * brush["opacity"])[..., None]
    rgb, under = held[..., :3], held[..., 3:]
    if brush["eraser"]:
        alpha = under * (1 - amount)
        out = np.concatenate([round_byte(rgb), round_byte(alpha)], axis=2)
        out[(out[..., 3] == 0) & (amount[..., 0] > 0)] = 0
    else:
        alpha = amount + under * (1 - amount)
        color = np.array(brush["color"]) / 255.0
        mixed = (color * amount + rgb * under * (1 - amount)) / np.where(alpha == 0, 1, alpha)
        out = np.concatenate([round_byte(mixed), round_byte(alpha)], axis=2)
    out = np.where(amount > 0, out, round_byte(held))
    return out.astype(int).flatten().tolist()

def fixtures():
    rng = np.random.default_rng(7)
    noise = lambda side: rng.integers(0, 256, side * side * 4).tolist()
    compose = []
    for mode in ["normal", "multiply", "screen", "overlay", "add", "darken", "lighten"]:
        sheets = [{"pixels": noise(3), "opacity": 1.0, "blend": "normal"}, {"pixels": noise(3), "opacity": 0.75, "blend": mode}]
        compose.append({"id": mode, "side": 3, "sheets": sheets, "expected": composite(3, sheets)})
    strokes = []
    flat = lambda side, rgba: rgba * (side * side)
    base = {"color": [200, 30, 30], "radius": 3.0, "hardness": 0.5, "opacity": 1.0, "spacing": 0.25, "square": False, "eraser": False}
    for name, side, under, change in [
        ("falloff-reaches-zero", 16, [0, 0, 0, 0], {"points": [[0.5, 0.5]], "hardness": 0.0, "radius": 4.0}),
        ("stroke-opacity-does-not-build-up", 16, [0, 0, 0, 0], {"points": [[0.4, 0.5], [0.55, 0.5]], "opacity": 0.5, "hardness": 1.0}),
        ("source-over-mixes", 16, [20, 80, 200, 128], {"points": [[0.5, 0.5]], "opacity": 0.5}),
        ("spacing-connects-neighbours", 32, [0, 0, 0, 0], {"points": [[0.3, 0.3], [0.45, 0.4]], "radius": 1.0, "hardness": 1.0}),
        ("far-points-stay-apart", 32, [0, 0, 0, 0], {"points": [[0.1, 0.5], [0.9, 0.5]], "radius": 2.0}),
        ("square-pixel-brush", 16, [255, 255, 255, 255], {"points": [[0.5, 0.5]], "radius": 1.0, "square": True}),
        ("eraser-removes-alpha", 16, [10, 20, 30, 255], {"points": [[0.5, 0.5]], "eraser": True, "opacity": 0.5, "hardness": 1.0}),
    ]:
        brush = {**base, **change}
        pixels = flat(side, under)
        strokes.append({"id": name, "side": side, "under": under, "brush": brush, "expected": stroke(side, pixels, brush)})
    return {"oracle": "Pillow ImageChops + NumPy", "compose": compose, "strokes": strokes}

if __name__ == "__main__":
    target = texture / "🖌️compose/🔣️.json"
    target.write_text(json.dumps(fixtures(), separators=(",", ":")) + "\n")
    print(target)
