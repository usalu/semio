"""Compute the retained command tail independently using Python's UTF-16 codec."""

import json
import sys


fixture = json.load(sys.stdin)
limit = fixture["maximumCharacters"]
answers = []
for case in fixture["cases"]:
    answer = {}
    for stream in ("stdout", "stderr"):
        text = "".join(fragment["chunk"] * fragment["repeat"] for fragment in case[stream])
        answer[stream] = text.encode("utf-16-le")[-2 * limit:].decode("utf-16-le", errors="ignore")
    answers.append(answer)
print(json.dumps(answers, ensure_ascii=False))
