#!/usr/bin/env python3
"""🐍️ Independent reading of the killed-run rule, written from the documented wording of the death notes and not from the TypeScript (standard library only): a test run whose output carries the note of a child that was ended with SIGKILL, SIGTERM, SIGINT or SIGHUP (English or German, with or without a named sender or warden) was ended from outside; any other signal, a death without a signal and a plain failing test are the run's own failure. Reads `{cases}` on stdin and prints the expected `killed` of every case."""
import json
import re
import sys

EXTERNAL = {"SIGKILL", "SIGTERM", "SIGINT", "SIGHUP"}
NOTES = (
    re.compile(r"process \d+ (?:died from|was ended with) (\w+) \(status"),
    re.compile(r"Prozess \d+ (?:starb an|wurde mit) (\w+) \(Status"),
)


def killed(detail):
    for note in NOTES:
        for match in note.finditer(detail):
            if match.group(1) in EXTERNAL:
                return True
    return False


if __name__ == "__main__":
    document = json.load(sys.stdin)
    print(json.dumps({"killed": [killed(case["detail"]) for case in document["cases"]]}))
