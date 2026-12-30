"""📐 Reconcile a fail-closed shared park observation with the current TS loop."""

from pathlib import Path
import difflib
import hashlib

TICKET = Path(__file__).parent
OUTPUT = TICKET / "🗑️generated"
ROOT = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica")
PARK = ROOT / "🅿️park/🟦️.ts"
LOOP = ROOT / "🟦️.ts"
PINS = {PARK: "35a6fad0642f3c0b880f852066285adfb1ffec2c390c8285f04b53c621fa2ebf",
        LOOP: "bd810e6b8981feaa8106fd8ae68018028c0351425cd8d647804a8b5297b3a222"}


def base(path):
    """🔏 Pin reviewed source bytes before calculating the patch."""
    raw = path.read_bytes()
    if hashlib.sha256(raw).hexdigest() != PINS[path]:
        raise ValueError(f"{path}: reviewed base moved")
    return raw.decode()


def replace(source, old, new):
    """🧩 Refuse changed or ambiguous patch anchors."""
    if source.count(old) != 1:
        raise ValueError(f"unmatched source anchor: {old}")
    return source.replace(old, new)


def main():
    """📦 Prepare one exact-source review patch and an isolated helper module."""
    park, loop = base(PARK), base(LOOP)
    observer = (TICKET / "park-switch-candidate.txt").read_text()
    revised = replace(park, "import {mkdir,", "import {lstat,mkdir,")
    revised = replace(revised, "import {join}", "import {dirname,join}")
    anchor = "/** 🅿️ Reads the park record"
    revised = replace(revised, anchor, observer + "\n" + anchor)
    new_loop = replace(loop, "import {readParkV1}", "import {parkAllowsSyncV1}")
    new_loop = replace(new_loop, "await readParkV1(settings.storeRoot,settings.originId)===undefined",
                       "await parkAllowsSyncV1(settings.storeRoot,settings.originId)")
    patch = "".join("".join(difflib.unified_diff(a.splitlines(keepends=True),b.splitlines(keepends=True),f"a/{p}",f"b/{p}"))
                    for p,a,b in [(PARK,park,revised),(LOOP,loop,new_loop)])
    with (OUTPUT / "park-switch.patch").open("x") as stream:
        stream.write(patch)
    canonical = (ROOT / "📶️protocol/🟦️.ts").resolve()
    scratch = replace(revised, '"../📶️protocol/🟦️.ts"', f'"{canonical}"')
    with (OUTPUT / "psw.ts").open("x") as stream:
        stream.write(scratch)
    print("patchSha256", hashlib.sha256(patch.encode()).hexdigest())


if __name__ == "__main__":
    main()
