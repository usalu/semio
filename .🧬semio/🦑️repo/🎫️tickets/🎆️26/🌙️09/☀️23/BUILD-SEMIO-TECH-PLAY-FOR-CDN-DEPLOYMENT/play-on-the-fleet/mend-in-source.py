"""🩹 Changes one exact text in one file of the laid source, keeps the old file beside the source once, notes it in the overlay record, and gives every piece that needs the named crate a new id and the folder instead of the old digest. Usage: python3 -I mend-in-source.py <file below the source> <old text> <new text> <crate that was broken> <why>"""
import hashlib, json, os, sys

file, old, new, crate, why = sys.argv[1:]
root = os.path.expanduser("~/.local/share/semio/" + os.environ.get("PLAY_SOURCE", ""))
assert os.path.basename(root) not in ("", "semio", "play-whole-folder"), "play-whole-folder is frozen since 1 January 2027, 02:14 (digest b86da729…): name a new copy in PLAY_SOURCE"
path, kept = f"{root}/{file}", f"{root}.before-fix/{file}"
text = open(path, encoding="utf8").read()
assert text.count(old) == 1, text.count(old)
if not os.path.exists(kept):
    os.makedirs(os.path.dirname(kept), exist_ok=True)
    open(kept, "w", encoding="utf8").write(text)
text = text.replace(old, new)
open(path, "w", encoding="utf8").write(text)
record = json.load(open(root + ".overlay.json", encoding="utf8"))
record[file] = {"stage": "by hand: " + why, "sha256": hashlib.sha256(text.encode()).hexdigest()}
with open(root + ".overlay.json", "w", encoding="utf8") as out:
    json.dump(record, out, ensure_ascii=False, indent=1)
pool = {json.loads(line)["id"] for line in open(os.path.expanduser("~/.local/share/semio/rce-logs/20261231/pool.jsonl"), encoding="utf8") if line.strip()}
pieces = [json.loads(line) for line in open("play-pieces.jsonl", encoding="utf8")]
turned = []
for piece in pieces:
    if crate in piece["crates"]:
        name = piece["id"].split("-", 2)[2]
        number = 1
        while (key := f"play-fix{number}-{name}") in pool:
            number += 1
        piece.update(id=key, folder=os.path.basename(root), extra=["--artifact-tool=plugin-describe"])
        turned.append(piece)
seen, rest = set(), []
for piece in [one for one in pieces if one not in turned and one["id"] in pool] + turned + [one for one in pieces if one not in turned and one["id"] not in pool]:
    if piece["id"] not in seen:
        seen.add(piece["id"])
        rest.append(piece)
with open("play-pieces.jsonl.next", "w", encoding="utf8") as out:
    out.writelines(json.dumps(piece, ensure_ascii=False) + "\n" for piece in rest)
os.rename("play-pieces.jsonl.next", "play-pieces.jsonl")
print("mended;", len(turned), "pieces turned:", *[piece["id"] for piece in turned])
