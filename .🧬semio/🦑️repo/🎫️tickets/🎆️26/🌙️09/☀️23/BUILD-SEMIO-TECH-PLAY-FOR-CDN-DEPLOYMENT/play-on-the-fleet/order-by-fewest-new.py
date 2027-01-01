"""🪜 Orders the pieces that are not in the pool yet: each next one is that with the fewest crates nobody has built, counted from the components built so far. So small ones come early; each of them also lowers the median from which a Mac books the next unmeasured library. Pieces with `needs` keep their place at the end. Usage: python3 -I order-by-fewest-new.py <built component,…>"""
import json, os, sys

closures = {row["component"]: set(row["names"]) for row in json.load(open("closures/whole.json"))}
have = set().union(*(closures[name] for name in sys.argv[1].split(",")))
pool = {json.loads(line)["id"] for line in open(os.path.expanduser("~/.local/share/semio/rce-logs/20261231/pool.jsonl"), encoding="utf8") if line.strip()}
pieces = [json.loads(line) for line in open("play-pieces.jsonl", encoding="utf8")]
inside = [piece for piece in pieces if piece["id"] in pool]
free = [piece for piece in pieces if piece["id"] not in pool and not piece.get("needs")]
held = [piece for piece in pieces if piece["id"] not in pool and piece.get("needs")]
order = []
while free:
    best = min(free, key=lambda piece: (len(set(piece["crates"]) - have), piece["id"]))
    order.append((len(set(best["crates"]) - have), best))
    have |= set(best["crates"])
    free.remove(best)
with open("play-pieces.jsonl.next", "w", encoding="utf8") as file:
    file.writelines(json.dumps(piece, ensure_ascii=False) + "\n" for piece in [*inside, *(piece for _, piece in order), *held])
os.rename("play-pieces.jsonl.next", "play-pieces.jsonl")
print(len(inside), "in the pool,", len(held), "held; next:", ", ".join(f"{piece['id'].split('-', 2)[2]} {new}" for new, piece in order))
