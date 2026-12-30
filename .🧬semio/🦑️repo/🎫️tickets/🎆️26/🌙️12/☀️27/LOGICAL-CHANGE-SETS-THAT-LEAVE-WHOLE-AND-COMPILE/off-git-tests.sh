#!/bin/sh
# usage: through hub-slot.py. The 24 test files whose git environment changed, the toolchain test and the byte-code test, over the stage.
cd "${0%/.🧬semio/*}" || exit 9
S="$HOME/.local/share/semio/tests-off-git-stage"
python3 - "$S" <<'P' | tr '\n' '\0' | xargs -0 nice -n 10 repo --language=en stage test "$S" --
import json,sys
for p in json.load(open(sys.argv[1]+"/stage.json"))["bases"]:
    if "🧪️tests/" in p and not p.endswith("🌪️harness.ts"):print(p)
P
echo "OFF GIT EXIT $?"
