#!/bin/sh
# 1️⃣ Group 1 of the final merge, in order, into one tree (each step checked before and after): sh apply.sh <root>
T="$(cd "$(dirname "$0")/.." && pwd)"; R="$1"; [ -d "$R/✏️s" ] || { echo "usage: sh apply.sh <tree>" >&2; exit 2; }
step() {
  name="$1"; shift
  echo "== $name"; "$@" --check; "$@" || { echo "FAILED $name"; exit 1; }
}
P="python3 -B"
step digest-bulk       $P "$T/digest-bulk/apply.py" --root "$R"
step args-declare      $P "$T/args-declare/apply.py" --root "$R"
step camera-args       $P "$T/camera-args/apply.py" --root "$R"
step args-declare-more $P "$T/args-declare-more/apply.py" --root "$R"
step args-law          $P "$T/args-law/install.py" --root "$R"
step pickers           $P "$T/pickers/apply.py" --root "$R"
step file-argument     $P "$T/file-argument/apply.py" --root "$R"
echo "== law"; $P "$T/args-law/check.py" --root "$R"
