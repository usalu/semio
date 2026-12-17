from copy import deepcopy
from json import loads
from pathlib import Path
from random import Random
from re import fullmatch

root = Path(__file__).resolve().parents[7]
tests = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧩️artifact-app-frames/🧪️tests"
schema = loads((tests / "projection-capture.schema.json").read_text())
corpus = loads((tests / "projection-capture.json").read_text())
pattern = schema["properties"]["stamp"]["properties"]["generation"]["pattern"]


def valid(value):
    if not isinstance(value, dict) or set(value) != {"owner-session", "stamp", "snapshot-pack"}:
        return False
    stamp = value["stamp"]
    if not isinstance(stamp, dict) or set(stamp) != {"artifact-id", "schema", "applied-edit-ids", "redo-edit-ids", "checkpoint-id", "generation"}:
        return False
    nonempty = lambda item: isinstance(item, str) and bool(item)
    ids = lambda items: isinstance(items, list) and all(nonempty(item) for item in items)
    generation = stamp["generation"]
    pack = value["snapshot-pack"]
    return (nonempty(value["owner-session"]) and nonempty(stamp["artifact-id"]) and nonempty(stamp["schema"])
            and ids(stamp["applied-edit-ids"]) and ids(stamp["redo-edit-ids"])
            and (stamp["checkpoint-id"] is None or nonempty(stamp["checkpoint-id"]))
            and isinstance(generation, str) and generation.isascii() and generation.isdecimal()
            and (generation == "0" or not generation.startswith("0")) and int(generation) < 2**64
            and isinstance(pack, list) and all(type(byte) is int and 0 <= byte <= 255 for byte in pack))


cases = {case["name"]: case["capture"] for case in corpus["cases"]}
for case in corpus["cases"]:
    assert valid(case["capture"]) == case["valid"], case["name"]
for case in corpus["comparisons"]:
    left, right = cases[case["left"]], cases[case["right"]]
    assert ((left["owner-session"], left["stamp"]) == (right["owner-session"], right["stamp"])) == case["same"], case
random = Random(42)
numbers = [0, 2**64 - 1, 2**64, 10**19] + [random.randrange(2**64 + 100) for _ in range(10000)]
for number in numbers:
    capture = deepcopy(cases["genesis"])
    capture["stamp"]["generation"] = str(number)
    assert bool(fullmatch(pattern, str(number))) == valid(capture), number
print(f"Validated {len(corpus['cases'])} captures, {len(corpus['comparisons'])} comparisons and {len(numbers)} generation boundaries")
