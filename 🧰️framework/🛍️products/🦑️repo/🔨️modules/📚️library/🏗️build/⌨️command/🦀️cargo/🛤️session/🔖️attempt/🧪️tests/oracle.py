import csv
import sys

with open(sys.argv[1], encoding="utf-8", newline="") as stream:
    for row in csv.DictReader(stream, delimiter="\t"):
        matched = (
            row["observed"] in ("exact", "repeated") and row["settled"] == row["classified"] == "101"
            and row["pure"] == "yes" and row["cancelled"] == "no" and row["sequence"] == "2"
            and row["source"] == "same"
        )
        assert matched == (row["allowed"] == "yes"), row["scenario"]
        print(row["scenario"])

with open(sys.argv[2], encoding="utf-8", newline="") as stream:
    for row in csv.DictReader(stream, delimiter="\t"):
        args = row["args"].split(" -- ", 1)[0].split()
        locked = bool({"--locked", "--frozen"}.intersection(args))
        manifests = []
        for i, word in enumerate(args):
            if word == "--manifest-path":
                manifests.append(args[i + 1] if i + 1 < len(args) else "")
            if word.startswith("--manifest-path="):
                manifests.append(word.partition("=")[2])
        selected = "-" if not locked or len(manifests) > 1 or "" in manifests else (manifests or ["Cargo.toml"])[0]
        assert selected == row["manifest"], row["scenario"]
        print(row["scenario"])
