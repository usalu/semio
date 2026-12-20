import csv
import sys

with open(sys.argv[1], encoding="utf-8", newline="") as stream:
    for row in csv.DictReader(stream, delimiter="\t"):
        ack = (
            row["issued"] == "yes" and row["peer"] == "exact"
            and row["input"] == "same" and row["operation"] == "growth-attach"
        )
        accepted = ack and row["change"] == "none"
        assert (ack, accepted) == (row["ack"] == "yes", row["accepted"] == "yes"), row["scenario"]
        print(row["scenario"])
