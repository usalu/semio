"""🧯️ Names every file a patch adds as new although it exists on live: `patch -N` skips such a hunk and the check of most apply.sh does not see it."""
import glob, os, re, sys
bad = 0
for folder in sys.argv[1:]:
    for path in sorted(glob.glob(glob.escape(folder) + "/**/*.patch", recursive=True)) if os.path.isdir(folder) else [folder]:
        target = None
        for line in open(path, encoding="utf8", errors="replace"):
            if line.startswith("+++ "):
                target = re.sub(r'^\+\+\+ "?b/', "", line.rstrip("\n")).split("\t")[0].rstrip('"')
            elif line.startswith("@@ -0,0 ") and target and os.path.exists(target) and os.path.getsize(target):
                bad += 1
                print(path[-70:], "| new, but live has:", target[-90:])
print("files added as new although live has them:", bad)
sys.exit(1 if bad else 0)
