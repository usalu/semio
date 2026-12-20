import csv
import sys

with open(sys.argv[1], encoding="utf-8", newline="") as stream:
    for row in csv.DictReader(stream, delimiter="\t"):
        survives = row["detach"] == "yes" and row["disconnect"] != "before" and row["stop"] == "no"
        claimed = survives and row["owner"] == "same" and row["unit"] == "same"
        assert (claimed, int(survives)) == (row["claim"] == "yes", int(row["releases"])), row
        print(row["scenario"])
