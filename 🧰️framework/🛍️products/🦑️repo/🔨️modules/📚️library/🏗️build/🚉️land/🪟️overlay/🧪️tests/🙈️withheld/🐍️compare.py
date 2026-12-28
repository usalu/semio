"""🙈️ Second implementation of what the overlay must not reach: prints as JSON the bytes of every file below a live folder and the links of an overlay that lead into the given live paths.

Usage: python3 -I compare.py <live> <overlay> <withheld path>..."""
import hashlib
import json
import os
import sys

live, overlay, withheld = os.path.realpath(sys.argv[1]), sys.argv[2], sys.argv[3:]
held = {}
for folder, _, names in os.walk(live):
    for name in names:
        with open(os.path.join(folder, name), "rb") as handle:
            held[os.path.relpath(os.path.join(folder, name), live).replace(os.sep, "/")] = hashlib.sha256(handle.read()).hexdigest()
ways = []
for folder, folders, names in os.walk(overlay):
    for name in folders + names:
        path = os.path.join(folder, name)
        if os.path.islink(path):
            target = os.path.realpath(path)
            if any(target == os.path.join(live, row) or target.startswith(os.path.join(live, row) + os.sep) or os.path.join(live, row).startswith(target + os.sep) for row in withheld):
                ways.append(os.path.relpath(path, overlay).replace(os.sep, "/"))
print(json.dumps({"live": held, "ways": sorted(ways)}))
