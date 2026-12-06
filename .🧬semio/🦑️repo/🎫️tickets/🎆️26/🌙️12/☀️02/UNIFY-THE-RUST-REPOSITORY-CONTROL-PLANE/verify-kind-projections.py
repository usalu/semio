"""🌳 Compare public kind projections on a populated repository and independently inspect the records."""
from pathlib import Path
import hashlib
import json
import statistics
import subprocess
import sys
import time

generated = Path(__file__).parent / "🗑️generated"
root = generated / "tr-siblings"
subjects = [Path(arg).resolve() for arg in sys.argv[1:]]
assert len(subjects) in (1, 2)
assert (root / "work/sibling-179/59.rs").is_file()
cases = [
    (["--only-goal"], {"goal"}, {"Parent Goal", "Child Goal"}),
    (["--only-ticket"], {"ticket"}, {"Fixture Ticket"}),
    (["--only-goal", "--only-ticket"], {"goal", "ticket"}, {"Parent Goal", "Fixture Ticket"}),
    (["--only-goal", "--scope", "work/alpha"], set(), set()),
    (["--only-file", "--scope", "work/alpha/top.rs"], {"file"}, {"top.rs"}),
    (["--only-goal", "parent"], {"goal"}, {"Parent Goal"}),
]

def inspect(node, kinds, labels):
    if node["Kind"] != "category":
        kinds.add(node["Kind"])
        labels.add(node["Label"])
    for child in node.get("Children") or ():
        inspect(child, kinds, labels)

records = []
for args, expected_kinds, expected_labels in cases:
    reference = None
    samples = [[] for _ in subjects]
    for repeat in range(3):
        for index in (range(len(subjects)) if repeat % 2 == 0 else reversed(range(len(subjects)))):
            start = time.perf_counter()
            result = subprocess.run([subjects[index], "--repo", root, "--lang=en", "--json", "tree", "monorepo", *args], cwd=root, capture_output=True, timeout=90, check=True)
            samples[index].append((time.perf_counter() - start) * 1000)
            kinds, labels = set(), set()
            inspect(json.loads(result.stdout), kinds, labels)
            assert kinds == expected_kinds and expected_labels <= labels, (args, kinds, labels)
            if reference is None:
                reference = result.stdout
            assert reference == result.stdout, args
    records.append(dict(args=args, sha256=hashlib.sha256(reference).hexdigest(), bytes=len(reference), samplesMs=samples,
                        medianMs=list(map(statistics.median, samples))))
report = dict(subjects={str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in subjects}, cases=records)
out = generated / "routes" / ("kind-projections-paired.json" if len(subjects)==2 else "kind-projections-baseline.json")
out.write_text(json.dumps(report,indent=2))
print(out)
