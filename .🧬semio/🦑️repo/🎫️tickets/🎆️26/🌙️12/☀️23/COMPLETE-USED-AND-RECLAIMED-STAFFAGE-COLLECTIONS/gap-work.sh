#!/bin/zsh
# 🌉️ Token-free integration work for the time without agents: waits until no tool ran for four minutes, then source statements with republishing, everyPose list, shard plans, the every-pose proofs and the quick suites. Log: `🗑️generated/integration/gap.log`.
cd "${0:A:h}"; K="$PWD"; S="${K:h:h:h:h:h:h:h}/🎓️teaching/🏛️architecture/🧍️staffage"; BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
mkdir -p 🗑️generated/integration; exec > 🗑️generated/integration/gap.log 2>&1
until [ -z "$(find 🗑️generated/slots -name ledger -mmin -4)" ]; do sleep 20; done
date; python3 add-sources.py | tee /tmp/sources.txt | tail -90
grep -E 'patched' /tmp/sources.txt | grep -oE '(used|reclaimed)-[a-z0-9-]+' | sort -u | while read s; do python3 slot.py $BUN publish.ts $s | tail -1; done
python3 - <<'P'
import json, status
file = status.CATALOG.parent / "🧫️fixtures/🧊️catalog-silhouette/🔣️.json"
text = file.read_text(); listed = json.loads(text)["everyPose"]
for row in json.loads((status.HERE / "assign.json").read_text()):
    asset = json.loads((status.CATALOG / row["folder"] / row["slug"] / "🔣️.json").read_text())["asset"]
    if row["slug"] not in listed and any(s.get("kind") == "body" for r in asset["representations"].values() for g in (r.get("geometry") or {}).values() for s in g):
        last = f'"{listed[-1]}"'; at = text.index(last, text.index('"everyPose"')) + len(last)
        before = text[text.rfind("\n", 0, at) + 1:at]; indent = before[:len(before) - len(before.lstrip())]
        text = text[:at] + (f',\n{indent}"{row["slug"]}"' if before.strip() == last else f', "{row["slug"]}"') + text[at:]
        listed.append(row["slug"]); print("everyPose +", row["slug"])
assert json.loads(text)["everyPose"] == listed; file.write_text(text)
P
cd "$S"; for t in 🧪️tests/🧊️model-catalog/🧮️units/🟦️.ts 🧪️tests/🧊️model-catalog/🏭️folders/🟦️.ts 🧪️tests/🧊️catalog-silhouette/🏭️folders/🟦️.ts 🧪️tests/🧊️three-views/🏭️folders/🟦️.ts; do echo "== $t"; python3 "$K/slot.py" $BUN "$t" | tail -3; done
cd "$K"; for s in reclaimed-panel-door reclaimed-cast-iron-radiator used-clothes-airer used-pram-gate-barrier used-saxophone used-bagpipes used-metronome-and-tuner-kit used-instrument-flight-cases used-spiral-duct-bundle used-roof-exhaust-fan used-swirl-diffuser-crate used-dry-cooler used-stainless-flue-sections; do echo "== every pose $s"; python3 slot.py $BUN prove-every-pose.ts $s | tail -6; done
date; ./run-suites.sh gap-quick quick ✅️asset-validation 🏷️tag-titles ⚡️asset-power 🧬️schema-conformance 🧊️volume-schema 🎭️style-scales 🪞️representation-copied 🧊️volumes-rules 🧊️volumes-connected
date; echo GAPDONE
