"""🔬️ Independent oracle for the canonical Wake and command-page Poll wires: python3 🐍️poll-wire-oracle.py [fixture-dir]

Judges every fixture row with Python's own JSON parser and a regular expression (no code shared with the Rust decoders): `valid` is the serde contract, `canonical` the exact byte shape the guest's inline decoder admits. Also states the cost law the fast paths establish: one work unit per wire byte plus two, against the generic decoder's per-token cost.
"""
import json, os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, *[".."] * 7))
FIXTURES = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "🧰️framework", "🛍️products", "💻️os", "🔨️modules", "🔌️plugin", "⚛️reactor", "🎟️context", "🌉️call", "📥️input", "🧪️tests")
U64, U32, U8 = (1 << 64) - 1, (1 << 32) - 1, 255
NUM = r"(?:0|[1-9][0-9]*)"
LIMITS = r"\[" + ",".join([NUM] * 11) + r"\]"
WAKE = re.compile(r'\{"Poll":\{"events":\["wake"\],"command_page":null,"cold_pair_page":null,"limits":(' + LIMITS + r')\}\}')
KEYS = [("owner", U64), ("generation", U64), ("commandIndex", U32), ("commandCount", U32), ("instance", U32), ("seq", U64), ("kind", U8), ("pageIndex", U32), ("pageCount", U32), ("itemCount", U32), ("metadata", U32)]
CURSOR = r"\{" + ",".join(f'"{key}":({NUM})' for key, _ in KEYS) + r"\}"
PAGE = re.compile(r'\{"Poll":\{"events":\[\],"command_page":\[(?P<cursor>' + CURSOR + r'),\[(?P<body>(?:' + NUM + r'(?:,' + NUM + r')*)?)\]\],"cold_pair_page":null,"limits":(?P<limits>' + LIMITS + r')\}\}')
EVENTS = {"wake", "suspendRequest"}


def limits_ok(text):
    return all(int(part) <= U64 for part in json.loads(text))


def valid_wake(wire):
    try:
        poll = json.loads(wire)["Poll"]
    except (ValueError, KeyError, TypeError):
        return False
    return set(poll) == {"events", "command_page", "cold_pair_page", "limits"} and all(event in EVENTS for event in poll["events"]) and poll["command_page"] is None and poll["cold_pair_page"] is None and len(poll["limits"]) == 11 and all(isinstance(v, int) and 0 <= v <= U64 for v in poll["limits"])


def valid_page(wire):
    try:
        poll = json.loads(wire)["Poll"]
    except (ValueError, KeyError, TypeError):
        return False
    if set(poll) != {"events", "command_page", "cold_pair_page", "limits"} or poll["cold_pair_page"] is not None:
        return False
    if not all(event in EVENTS for event in poll["events"]) or len(poll["limits"]) != 11 or not all(isinstance(v, int) and 0 <= v <= U64 for v in poll["limits"]):
        return False
    page = poll["command_page"]
    if not (isinstance(page, list) and len(page) == 2 and isinstance(page[0], dict) and isinstance(page[1], list)):
        return False
    if set(page[0]) != {key for key, _ in KEYS} or not all(isinstance(page[0][key], int) and 0 <= page[0][key] <= bound for key, bound in KEYS):
        return False
    return len(page[1]) <= 4096 and all(isinstance(v, int) and 0 <= v <= U8 for v in page[1])


def canonical_page(wire):
    match = PAGE.fullmatch(wire)
    if not match:
        return False
    cursor = match.group('cursor')
    values = re.findall(r':(' + NUM + ')', cursor)
    if any(int(value) > bound for value, (_, bound) in zip(values, KEYS)):
        return False
    body = match.group('body')
    return len(body.split(",") if body else []) <= 4096 and all(int(v) <= U8 for v in (body.split(",") if body else [])) and all(int(v) <= U64 for v in json.loads(match.group('limits')))


def canonical_wake(wire):
    match = WAKE.fullmatch(wire)
    return bool(match) and limits_ok(match.group(1))


def check(name, judge_valid, judge_canonical):
    rows = json.load(open(os.path.join(FIXTURES, name)))
    failures = []
    for row in rows:
        if judge_valid(row["wire"]) != row["valid"]:
            failures.append(f'{name}/{row["name"]}: valid')
        if judge_canonical(row["wire"]) != row["canonical"]:
            failures.append(f'{name}/{row["name"]}: canonical')
        if row["canonical"] and not row["valid"]:
            failures.append(f'{name}/{row["name"]}: canonical without valid')
    return len(rows), failures


total, failures = 0, []
for name, valid, canonical in (("🧫️wake-poll.json", valid_wake, canonical_wake), ("🧫️command-page-poll.json", valid_page, canonical_page)):
    count, found = check(name, valid, canonical)
    total += count
    failures += found
print(json.dumps({"rows": total, "failures": failures, "verdict": "PASS" if not failures else "FAIL"}, ensure_ascii=False))
sys.exit(1 if failures else 0)
