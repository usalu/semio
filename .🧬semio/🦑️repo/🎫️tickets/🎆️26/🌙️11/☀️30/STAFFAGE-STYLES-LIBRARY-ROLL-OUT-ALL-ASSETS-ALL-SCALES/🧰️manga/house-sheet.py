"""🗞️ Contact sheet of one manga house for the coordinator: 1:50 elevation, front, plan and axonometric plus the 1:200 and 1:500 elevation, composed from the PNGs of `house-look.ts` into `<houses ticket>/🗑️generated/review/manga/<slug>.png` (1600 px wide). Run: `python3 house-sheet.py <slug>` after the look jobs of 1:50, 1:200 and 1:500."""
import glob, os, struct, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
SHOTS = os.path.join(os.path.dirname(HERE), "🗑️generated/manga/houses")
REVIEW = os.path.join(glob.glob(os.path.join(HERE, "../../../../*12/*10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY"))[0], "🗑️generated/review/manga")
CHROME = [c for c in (os.environ.get("CHROME"), "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "/usr/bin/google-chrome", "/usr/bin/chromium", "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe") if c and os.path.exists(c)]


def size(path):
    """📐️ Width and height of a PNG from its header."""
    with open(path, "rb") as file:
        return struct.unpack(">II", file.read(24)[16:24])


def main():
    slug = sys.argv[1]
    cells = [f"{slug}-50-2d-elevation.png", f"{slug}-50-2d-front.png", f"{slug}-50-2d-plan.png", f"{slug}-50-3d-front-left+back-right.png", f"{slug}-200-2d-elevation.png", f"{slug}-500-2d-elevation.png"]
    missing = [c for c in cells if not os.path.exists(os.path.join(SHOTS, c))]
    if missing or not CHROME:
        raise SystemExit(f"house-sheet: missing {missing or 'Chrome'}")
    wide, rows, total = 792, [], 8
    for left, right in zip(cells[::2], cells[1::2]):
        tall = max(round(size(os.path.join(SHOTS, c))[1] * wide / size(os.path.join(SHOTS, c))[0]) for c in (left, right))
        rows.append("".join(f'<img src="file://{os.path.join(SHOTS, c)}" style="width:{wide}px;vertical-align:top">' for c in (left, right)))
        total += tall + 4
    os.makedirs(REVIEW, exist_ok=True)
    page, shot = os.path.join(SHOTS, slug + "-sheet.html"), os.path.join(REVIEW, slug + ".png")
    open(page, "w").write(f'<html><body style="margin:8px;background:#fff;width:1584px">{"".join(f"<div>{row}</div>" for row in rows)}</body></html>')
    subprocess.run([CHROME[0], "--headless=new", "--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=1", f"--screenshot={shot}", f"--window-size=1600,{total + 8}", f"file://{page}"], capture_output=True)
    print(f"   {shot} {size(shot)}" if os.path.exists(shot) else "   house-sheet: no screenshot")


main()
