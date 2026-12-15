"""📝️ Replaces exact texts of a catalog file and keeps every other byte: describe.py <asset id> — the replacements of the asset are the table below (each old text must occur exactly once; a text already replaced is skipped)."""
import glob, json, sys

ROOT = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
TEXTS = {
    "dairy-cow": [
        ("each hoof is on the ground 68 % of the cycle, so two to four hooves always carry", "each hoof is on the ground 78 % of the cycle, so three or four hooves always carry"),
        ("jede Klaue steht 68 % des Zyklus am Boden, sodass stets zwei bis vier Klauen tragen", "jede Klaue steht 78 % des Zyklus am Boden, sodass stets drei oder vier Klauen tragen"),
    ],
    "horse": [
        ("each hoof is on the ground 64 % of the cycle, so two to four hooves always carry", "each hoof is on the ground 78 % of the cycle, so three or four hooves always carry"),
        ("jeder Huf steht 64 % des Zyklus am Boden, sodass stets zwei bis vier Hufe tragen", "jeder Huf steht 78 % des Zyklus am Boden, sodass stets drei oder vier Hufe tragen"),
    ],
    "goat": [
        ("touch down at quarter-cycle intervals; each hoof is on the ground two thirds of the cycle.", "touch down at quarter-cycle intervals; each hoof is on the ground 78 % of the cycle, so three or four hooves always carry."),
        ("setzen im Viertelzyklus auf; jede Klaue steht zwei Drittel des Zyklus am Boden.", "setzen im Viertelzyklus auf; jede Klaue steht 78 % des Zyklus am Boden, sodass stets drei oder vier Klauen tragen."),
    ],
    "pig": [
        ("touch down at quarter-cycle intervals; each hoof is on the ground two thirds of the cycle.", "touch down at quarter-cycle intervals; each hoof is on the ground 78 % of the cycle, so three or four hooves always carry."),
        ("setzen im Viertelzyklus auf; jede Klaue steht zwei Drittel des Zyklus am Boden.", "setzen im Viertelzyklus auf; jede Klaue steht 78 % des Zyklus am Boden, sodass stets drei oder vier Klauen tragen."),
    ],
    "sheep": [
        ("each hoof is on the ground two thirds of the cycle, so two to four hooves always carry", "each hoof is on the ground 78 % of the cycle, so three or four hooves always carry"),
        ("jede Klaue steht zwei Drittel des Zyklus am Boden, sodass stets zwei bis vier Klauen tragen", "jede Klaue steht 78 % des Zyklus am Boden, sodass stets drei oder vier Klauen tragen"),
    ],
    "roe-deer": [
        ("each hoof is on the ground 65 % of the cycle, so three or four hooves always carry", "each hoof is on the ground 78 % of the cycle, so three or four hooves always carry"),
        ("jeder Huf steht 65 % des Zyklus am Boden, sodass stets drei oder vier Hufe tragen", "jeder Huf steht 78 % des Zyklus am Boden, sodass stets drei oder vier Hufe tragen"),
    ],
    "labrador-dog": [
        ("each paw is on the ground 65 % of the cycle, so three or four paws always carry", "each paw is on the ground 78 % of the cycle, so three or four paws always carry"),
        ("jede Pfote steht 65 % des Zyklus am Boden, sodass stets drei oder vier Pfoten tragen", "jede Pfote steht 78 % des Zyklus am Boden, sodass stets drei oder vier Pfoten tragen"),
    ],
    "domestic-cat": [
        ("each paw is on the ground 62.5 % of the cycle, so three or four paws always carry", "each paw is on the ground 78 % of the cycle, so three or four paws always carry"),
        ("jede Pfote steht 62,5 % des Zyklus am Boden, sodass stets drei oder vier Pfoten tragen", "jede Pfote steht 78 % des Zyklus am Boden, sodass stets drei oder vier Pfoten tragen"),
    ],
    "hedgehog": [
        ("each foot on the ground 66 % of the 0.8 s cycle", "each foot on the ground 78 % of the 0.68 s cycle, so three or four feet always carry"),
        ("jeder Fuß steht 66 % des 0,8-s-Zyklus am Boden", "jeder Fuß steht 78 % des 0,68-s-Zyklus am Boden, sodass stets drei oder vier Füße tragen"),
    ],
}

path = glob.glob(f"{ROOT}/*/{sys.argv[1]}/🔣️.json")[0]
text = open(path, encoding="utf-8").read()
done = 0
for old, new in TEXTS[sys.argv[1]]:
    if text.count(new) == 1 and text.count(old) == 0:
        continue
    if text.count(old) != 1:
        sys.exit(f"{sys.argv[1]}: {text.count(old)} occurrences of: {old}")
    text = text.replace(old, new)
    done += 1
json.loads(text)
if done:
    open(path, "w", encoding="utf-8").write(text)
print(f"{sys.argv[1]}: {done} text(s) replaced")
