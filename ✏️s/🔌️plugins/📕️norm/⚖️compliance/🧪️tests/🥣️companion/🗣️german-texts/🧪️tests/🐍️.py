"""🐍️ Twin of the German texts rule over the shared table, written with regular expressions."""
import json
import re
from pathlib import Path

TABLE = json.loads((Path(__file__).parent / "🔣️.json").read_text(encoding="utf-8"))
OUTER = r'[()\[\]{};:!?„“"\']'


def bare(word):
    return re.sub(rf"^{OUTER}+|{OUTER}+$", "", word).rstrip(".,")


def decimal(word, mark):
    return re.fullmatch(rf"[-−+=≤≥<>≈]*[0-9]+{re.escape(mark)}[0-9][^.,]*", bare(word)) is not None


def reference(word):
    word = word.lstrip("([")
    return word.startswith("§") or word.rstrip(",:") in TABLE["references"] or re.match(r"[0-9].*-", word) is not None


def faults(text, names):
    for name in filter(None, names):
        text = text.replace(name, " ")
    words = [part for word in text.split() for part in re.findall(r"[^=/]*[=/]|[^=/]+", word)]
    found, cited, listed = [], False, False
    for index, word in enumerate(words):
        before = words[index - 1] if index else ""
        enclosed = word.startswith("(") and word.rstrip(".,;:").endswith(")")
        point = decimal(word, ".")
        clause = point and (enclosed or reference(before) or cited and (before.endswith(",") or before in TABLE["links"]))
        if point and not clause:
            found.append(f"point {bare(word)}")
        cited = clause or reference(word) or cited and word in TABLE["links"]
        comma = decimal(word, ",")
        if comma and listed:
            found.append(f"list {bare(word)}")
        listed = comma and word.endswith(",")
        token = bare(word)
        if not re.search(r"[0-9._@\[\]#]", token) and not any(a.islower() and b.isupper() for a, b in zip(token, token[1:])):
            found.extend(f"english {part}" for part in re.findall(r"[^\W\d_]+", token) if part.lower() in TABLE["english"])
    return found


def test_the_twin_finds_the_faults_of_the_table():
    for case in TABLE["texts"]:
        assert faults(case["text"], case["names"]) == case["faults"], case["text"]


if __name__ == "__main__":
    test_the_twin_finds_the_faults_of_the_table()
    print(f"{len(TABLE['texts'])} texts agree")
