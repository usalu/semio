import csv
import sys

with open(sys.argv[1], encoding="utf-8", newline="") as stream:
    for row in csv.DictReader(stream, delimiter="\t"):
        kernel = (row["first_pid"], row["second_pid"], row["reported_pid"])
        birth = (row["first_birth"], row["second_birth"])
        boot = (row["first_boot"], row["second_boot"])
        present = all(value.isdecimal() and int(value) > 0 for value in kernel + birth + boot)
        stable = all(len(set(samples)) == 1 for samples in (kernel, birth, boot))
        assert (present and stable) == (row["accepted"] == "yes"), row["scenario"]
        print(row["scenario"])
