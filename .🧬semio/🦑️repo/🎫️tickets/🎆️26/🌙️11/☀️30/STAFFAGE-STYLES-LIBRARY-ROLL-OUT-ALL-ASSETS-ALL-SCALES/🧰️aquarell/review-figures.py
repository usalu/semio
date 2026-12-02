import json,subprocess,sys
from pathlib import Path
T=Path(__file__).resolve().parents[1]
category = "🌳️vegetation" if "--vegetation" in sys.argv else "👤️humans"
if "--animals" in sys.argv:
    category = "🐕️animals"
if "--furniture" in sys.argv:
    category = "🛋️furniture"
catalog = Path("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog")/category
generated = T/"🗑️generated/aquarell"
for slug in [arg for arg in sys.argv[1:] if not arg.startswith("--")]:
    frame = json.loads((generated/"frames"/(slug+".json")).read_text())
    clip = json.loads((catalog/slug/"🔣️.json").read_text())["asset"]["presentation"]["defaultClip"]
    scales = [int(k) for k,v in frame["ruler"].items() if "--volumes" not in sys.argv or not v["views"]]
    tasks = [] if "--clips" in sys.argv else [(n, "", []) for n in scales]
    if "--all" in sys.argv or "--clips" in sys.argv:
        tasks.append((100, "-"+clip, ["--clip", clip, "--t", "0.32"]))
    for scale, tag, extra in tasks:
        result = subprocess.run(["repo","tools","exec","--light","bun","--",str(T/"🧰️aquarell/c-look.ts"),
                                 "--asset",slug,"--scale",str(scale),"--tall","260",*extra],capture_output=True,text=True)
        (generated/f"review-{slug}-{scale}{tag}.txt").write_text(result.stdout)
        print(slug,scale,[line for line in result.stdout.splitlines() if "ENVELOPE!" in line or "silhouette" in line or "validateRendition" in line],flush=True)
        if result.returncode:
            raise SystemExit(result.stderr)
    if "--all" in sys.argv:
        subprocess.run(["repo","tools","exec","--light","bun","--",str(T/"🧰️aquarell/review-board.ts"),slug],check=True)
