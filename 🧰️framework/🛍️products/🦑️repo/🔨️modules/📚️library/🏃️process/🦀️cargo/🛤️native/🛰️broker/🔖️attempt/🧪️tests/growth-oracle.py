from csv import DictReader
from pathlib import Path

with Path(__file__).with_name("growth.tsv").open() as source:
    cases = list(DictReader(source, delimiter="\t"))

for case in cases:
    funded_parent = case["layout"] == "exact"
    requests = int(funded_parent)
    direct = case["connection"] == "wait"
    transferred = case["connection"] == "detach"
    same_attempt_chain = case["settlement"] == "pure" and case["retry"] == "same"
    accepted = funded_parent and (direct or transferred and same_attempt_chain)
    assert (accepted, requests) == (case["accept"] == "yes", int(case["acquires"])), case
print(f"{len(cases)} parent growth fixtures passed the independent oracle")
