"""unreferenced-contents.py: the contents of the store that no journal row, no snapshot and no deletion record names, with number, size and age; writes `<sha256> <bytes> <mtime>` rows. Reads only.

usage: python3 -I unreferenced-contents.py <list file>
"""
import collections
import glob
import os
import re
import sys
import time

STORE = "/Users/Shared/semio-store/v1/"
SHA = re.compile(rb"(?<![0-9a-f])[0-9a-f]{64}(?![0-9a-f])")


def main():
    begun, named = time.time(), set()
    newest = sorted((file for file in glob.glob(STORE + "snapshots/*/*.json") if not os.path.basename(file).startswith("._")), key=os.path.getmtime)[-2:]
    sources = glob.glob(STORE + "origins/*/segments/*.jsonl") + newest + glob.glob(STORE + "deletes/*/*.jsonl") + glob.glob(STORE + "conflicts/**/*.json*", recursive=True)
    sources = [file for file in sources if not os.path.basename(file).startswith("._")]
    for number, file in enumerate(sources):
        with open(file, "rb") as source:
            rest = b""
            while True:
                part = source.read(1 << 24)
                if not part:
                    break
                part = rest + part
                named.update(bytes.fromhex(hit.decode()) for hit in SHA.findall(part))
                rest = part[-64:]
        if number % 60 == 0:
            print(f"{time.time() - begun:5.0f} s, {number} of {len(sources)} sources, {len(named)} names", flush=True)
    print(f"{len(sources)} sources (2 newest snapshots), {len(named)} contents named", flush=True)
    total, count, ages, sizes = 0, 0, collections.Counter(), collections.Counter()
    with open(sys.argv[1], "w", encoding="utf8") as target:
        for prefix in sorted(os.listdir(STORE + "blobs")):
            if len(prefix) != 2:
                continue
            for item in os.scandir(STORE + "blobs/" + prefix):
                if len(item.name) != 64:
                    continue
                total += 1
                if bytes.fromhex(item.name) in named:
                    continue
                info = item.stat()
                age = (time.time() - info.st_mtime) / 86400
                label = next(text for limit, text in ((1, "touched within 1 day"), (3, "within 3 days"), (14, "within 14 days"), (1e9, "older")) if age <= limit)
                ages[label] += 1
                sizes[label] += info.st_size
                count += 1
                target.write(f"{item.name} {info.st_size} {int(info.st_mtime)}\n")
    print(f"{total} contents in the store, {count} named by nobody, {sum(sizes.values()) / 1e9:.2f} GB, {time.time() - begun:.0f} s")
    for label, number in ages.items():
        print(f"  {label}: {number}, {sizes[label] / 1e9:.2f} GB")


main()
