"""✂️ Replaces text in one file of the build copy: ced.py <path below the PDF base> <old> <new> [<old> <new>…]"""
import os, sys
path = os.path.join("/Users/ueli/.l/3f08/c/68730fa55cce/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base", sys.argv[1]); text = open(path, encoding="utf8").read()
for old, new in zip(sys.argv[2::2], sys.argv[3::2]):
    if text.count(old) != 1: sys.exit(f"{text.count(old)} matches: {old}")
    text = text.replace(old, new)
os.remove(path); open(path, "w", encoding="utf8").write(text)
