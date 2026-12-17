import csv
from pathlib import Path
with Path(__file__).with_name("png-sample-batch-cases.txt").open(encoding="utf-8",newline="") as stream:
    for row in csv.DictReader(stream,delimiter="|"):
        values=[int(row[k]) for k in ("available","items","fuel")]
        expected=int(row["expected"])
        assert min(*values,64)==expected
print("8 independent CSV fixture cases passed")
