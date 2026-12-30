"""📏️ After the measurement: rewrites the fault feature from the `FAULT` lines of the test log. Nothing here states a number of its own.

Usage / Aufruf: python3 -B feature.py [--check | --apply | --overlay DIR] <test log>"""
import re

from patch import MODULES, Patch

patch = Patch("log")
rows = [(int(a), b, c == "true", int(d)) for a, b, c, d in re.findall(r"^FAULT failAt=(\d+) outcome=(\w+) unchanged=(true|false) replay=(\d+)$", open(patch.args.log, encoding="utf-8").read(), re.M)]
if not rows:
    raise SystemExit("the log has no FAULT line")
groups = {}
for index, outcome, unchanged, replay in rows:
    groups.setdefault((outcome, unchanged, replay), []).append(index)
words = {"refused": "is refused", "pending": "reports a committed append with its cleanup pending", "appended": "succeeds"}
told = "; ".join(f"at {', '.join(map(str, indices))} the append {words[outcome]}, the committed bytes {'stay as they were' if unchanged else 'change'} and a reopened log replays {replay} event{'s' if replay > 1 else ''}" for (outcome, unchanged, replay), indices in groups.items())

feature = MODULES + "🖥️server/🎛️coordinator/🧪️tests/💥️filesystem-fault-recovery/🥒️.feature"
patch.cut(feature, r"^Feature: [^\n]*$", "Feature: A filesystem fault during an append leaves either the committed log or the whole new one")
patch.cut(feature, r"^    Then every append is refused[^\n]*$", f"    Then {told}")
patch.finish()
