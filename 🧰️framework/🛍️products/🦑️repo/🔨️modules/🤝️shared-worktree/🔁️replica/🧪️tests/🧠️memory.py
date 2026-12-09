"""🧠️ Independent oracle for the folded-directory counts of the replica: reads the live paths and the queried folded names (one per line, tab separated sections in two files) and prints, per queried name, how many live paths lie strictly below that directory, folding case with `str.lower` (the paths of the test are ASCII, where the fold of the replica is the lower-casing)."""
import json
import sys
from collections import Counter


def main(paths_file, keys_file):
    counts = Counter()
    with open(paths_file, encoding="utf-8") as handle:
        for line in handle:
            name = line.rstrip("\n").lower()
            position = name.find("/")
            while position > 0:
                counts[name[:position]] += 1
                position = name.find("/", position + 1)
    with open(keys_file, encoding="utf-8") as handle:
        keys = [line.rstrip("\n") for line in handle]
    print(json.dumps([counts.get(key, 0) for key in keys]))


main(sys.argv[1], sys.argv[2])
