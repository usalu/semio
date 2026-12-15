#!/bin/zsh
# ⏱️ Keeps the moment gate of the check CLI on the instants of the rule: gate-instants.sh. The rule judges a clip at `momentInstants` (every key, contact, phase and event time is judged 3/240 s before and after it, `📝️sonnet-moment.md` and `📝️sonnet-moment-design.md` section 2); the replica has set the call in `🩺️check/🟦️.ts` back to `balanceInstants`, which judges the numeric impulse of every key. Idempotent: it only rewrites that call and its import when they are set back again, under a repo claim of the lane.
source "${0:A:h}/env.sh"; cd "$R"
f="$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts"
grep -q 'momentProblems(asset, clip, momentInstants(clip, samples), control)' "$f" && { echo "gate instants: momentInstants"; exit 0 }
repo claim add "$f" --agent=fable-walkers-balance --note="fable-walkers-balance: the moment gate judges at momentInstants, as the rule states" --language=en > /dev/null 2>&1 || { echo "gate instants: claim refused"; exit 1 }
python3 - "$f" <<'P'
import sys
p = sys.argv[1]; s = open(p).read()
a = 'import { momentProblems } from "./⚖️moment/🟦️.ts";'
b = 'momentProblems(asset, clip, balanceInstants(clip, samples), control)'
assert s.count(b) == 1, "the call is neither form"
s = s.replace(a, 'import { momentInstants, momentProblems } from "./⚖️moment/🟦️.ts";').replace(b, 'momentProblems(asset, clip, momentInstants(clip, samples), control)')
open(p, "w").write(s)
P
echo "gate instants: set to momentInstants again"
