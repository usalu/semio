#!/bin/sh
# 🔬️ Compiles an assignment with every body page box shown in the log and reports the text padding of every frame junction: probe.sh <leaf> <lang>
set -e
H="$(cd "$(dirname "$0")" && pwd)"
"$H/compile.sh" "$1" "$2" 60 >/dev/null 2>&1 || true
cd "$H/🗑️generated/$1-$2"
python3 - "$2.tex" <<'PY'
import sys
p = sys.argv[1]; s = open(p, encoding="utf-8").read()
i = s.index("\n", s.index("\\documentclass"))
s = s[:i] + "\n\\AtBeginDocument{\\AddToHook{shipout/before}{\\ifnum\\value{page}>1 \\showboxdepth=5 \\showboxbreadth=100000 \\showbox\\ShipoutBox\\fi}}" + s[i:]
open(p, "w", encoding="utf-8").write(s)
PY
"$H/../../../../../../../.cache/b/t/m/print/tectonic/aarch64-apple-darwin/tectonic" -X compile "$2.tex" --keep-logs -Z continue-on-errors >/dev/null 2>&1 || true
python3 "$H/padding.py" "$2.log"
