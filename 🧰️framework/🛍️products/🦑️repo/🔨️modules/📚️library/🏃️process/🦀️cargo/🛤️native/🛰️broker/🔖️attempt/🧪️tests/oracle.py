import csv
import json
import re
import sys

with open(sys.argv[1], encoding="utf-8", newline="") as stream:
    for row in csv.DictReader(stream, delimiter="\t"):
        holds = (
            row["active"] == "yes"
            and row["lineage"] == "inside"
            and row["change"] in ("none", "advance")
            and row["request"] == "same"
            and row["eof"] == "no"
        )
        assert holds == (row["accepted"] == "yes"), row["scenario"]
        print(row["scenario"])

with open(sys.argv[2], encoding="utf-8") as stream:
    for case in json.load(stream):
        frame = case["frame"]
        exact = set(frame) == {"v", "op", "attempt", "sourceDigest", "localInputKey"}
        shape = (
            exact
            and type(frame["v"]) is int and frame["v"] == 1
            and frame["op"] in ("growth-attach", "growth-detach")
            and type(frame["attempt"]) is int and 1 <= frame["attempt"] <= (2**53 - 1)
            and all(isinstance(frame[key], str) and re.fullmatch("[a-f0-9]{64}", frame[key])
                    for key in ("sourceDigest", "localInputKey"))
        )
        assert shape == case["accepted"], case["name"]
        print(case["name"])
