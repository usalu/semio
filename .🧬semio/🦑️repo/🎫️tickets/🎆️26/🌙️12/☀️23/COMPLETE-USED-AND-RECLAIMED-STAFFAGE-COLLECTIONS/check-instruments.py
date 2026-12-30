"""🔎️ Coordinator check of one published asset: validators plus contact sheets of all scales, poses, clips and lists: `python3 check-instruments.py <category> <slug>`."""
import concurrent.futures, glob, json, os, pathlib, struct, subprocess, sys

category, slug = sys.argv[1:]
K = pathlib.Path(__file__).resolve().parent
R = K
while not (R / "CLAUDE.md").exists():
    R = R.parent
S = R / "🎓️teaching/🏛️architecture/🧍️staffage"
T = R / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
O = K / "🗑️generated/instruments"
O.mkdir(parents=True, exist_ok=True)
BUN = sorted(glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun")))[0]
F = next(path for path in S.glob(f"🗂️catalog/*/{slug}/🔣️.json"))
asset = json.loads(F.read_text())["asset"]


def run(*command):
    result = subprocess.run([sys.executable, str(K / "slot.py"), BUN, *map(str, command)], cwd=T, capture_output=True, text=True)
    return result.returncode, (result.stdout + result.stderr).strip()


def sheet(job):
    tool, *options = job
    code, output = run(tool, "--file", F, *options)
    path = output.splitlines()[-1] if output else ""
    return path if code == 0 and path.endswith(".png") else print("FAILED", job, code, output[-300:])


def duration(clip):
    return clip.get("duration") or clip.get("durationS") or clip.get("seconds") or 1


groups = {
    "body": [("r3-sheet.ts", "--scale", str(n)) for n in (50, 100, 200, 500)],
    "drawings": [("r3-2d.ts", "--scale", str(n)) for n in (50, 100, 200, 500)],
    "poses": [("r3-sheet.ts", "--scale", "50", "--pose", pose["id"]) for pose in asset["poses"][1:]],
    "clips": [("r3-sheet.ts", "--scale", "50", "--clip", clip["id"], "--t", str(round(duration(clip) * 0.4, 2))) for clip in asset["clips"]],
    "fields": [("r3-sheet.ts", "--scale", "50", "--list", name) for name in ("thermal", "structure")],
}
print("poses", [pose["id"] for pose in asset["poses"]], "clips", [(clip["id"], duration(clip)) for clip in asset["clips"]])
with concurrent.futures.ThreadPoolExecutor(6) as pool:
    valid = pool.submit(run, "r3-validate.ts", f"{category}/{slug}", "--catalog-only")
    check = pool.submit(run, S / "🔨️modules/🗂️catalog/🩺️check/🟦️.ts", "--file", F)
    pending = {name: [pool.submit(sheet, job) for job in jobs] for name, jobs in groups.items()}
    sheets = {name: [future.result() for future in futures] for name, futures in pending.items()}
    print(valid.result()[0], valid.result()[1].splitlines()[0])
    print(check.result()[0], [line for line in check.result()[1].splitlines() if "✓" in line or "✗" in line])


def pixels(path):
    bitmap = O / "tile.bmp"
    subprocess.run(["sips", "-z", "800", "1200", "-s", "format", "bmp", path, "--out", str(bitmap)], check=True, capture_output=True)
    data = bitmap.read_bytes()
    bitmap.unlink()
    offset, width, height, depth = struct.unpack_from("<I", data, 10)[0], *struct.unpack_from("<ii", data, 18), struct.unpack_from("<H", data, 28)[0]
    step, stride = depth // 8, (width * depth + 31) // 32 * 4
    rows = [data[offset + stride * row : offset + stride * row + width * step] for row in range(abs(height))]
    if step == 4:
        rows = [b"".join(row[index : index + 3] for index in range(0, len(row), 4)) for row in rows]
    return rows[::-1] if height > 0 else rows


for name, paths in sheets.items():
    paths = [path for path in paths if path]
    tiles = [pixels(path) for path in paths]
    if len(tiles) % 2:
        tiles.append([b"\xff" * 3600] * 800)
    if tiles:
        rows = [left + right for index in range(0, len(tiles), 2) for left, right in zip(tiles[index], tiles[index + 1])]
        body = b"".join(reversed(rows))
        bitmap, target = O / f"{slug}.bmp", O / f"{slug}.{name}.png"
        bitmap.write_bytes(b"BM" + struct.pack("<IHHI", 54 + len(body), 0, 0, 54) + struct.pack("<IiiHHIIiiII", 40, 2400, len(rows), 1, 24, 0, len(body), 2835, 2835, 0, 0) + body)
        subprocess.run(["sips", "-s", "format", "png", str(bitmap), "--out", str(target)], check=True, capture_output=True)
        bitmap.unlink()
        print(target)
    for path in paths:
        os.remove(path)
