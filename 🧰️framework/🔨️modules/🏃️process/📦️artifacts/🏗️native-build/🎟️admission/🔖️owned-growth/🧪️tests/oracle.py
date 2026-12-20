import csv
import sys

with open(sys.argv[1], encoding="utf-8", newline="") as stream:
    for row in csv.DictReader(stream, delimiter="\t"):
        sends = (
            row["attach"] == "exact" and row["pending"] == "exact"
            and row["timeout"] == "yes" and row["cancelled"] == "no"
        )
        proves = sends and row["ack"] == "exact"
        assert (sends, proves) == (row["sends"] == "yes", row["proves"] == "yes"), row["scenario"]
        print(row["scenario"])
