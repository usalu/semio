#!/bin/zsh
# 🚂️ Runs every suite that judges newly published assets in two `repo test-file` calls: the catalogue-wide suites with the main cases of the model and three-views sweeps and the React catalogue suites at level quick, then the silhouette case and the shards that hold the new assets (`shards-of.ts`) at level long. The verdicts are in `🗑️generated/integration/summary.txt`; `ALLDONE` ends it. With the argument `long` only the second call runs. Every silhouette shard runs, since the shards also hold the `everyPose` assets. Offload to other machines is off: a remote run drops `--level=long` and the environment.
K=${0:A:h}
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
export SEMIO_TEST_FILE_OFFLOAD=never
export SEMIO_STAFFAGE_MODEL_ASSETS=${SEMIO_STAFFAGE_MODEL_ASSETS:-$(python3 -c "import json,pathlib;k=pathlib.Path('$K');r=k.parents[6]/'🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔣️.json';ids={e['id'] for e in json.loads(r.read_text())['entries']};print(','.join(x['slug'] for x in json.loads((k/'assign.json').read_text()) if x['slug'] in ids))")}
[[ $1 == long ]] || "$K/run-suites.sh" quick quick ✅️asset-validation 🏷️tag-titles ⚡️asset-power 🧬️schema-conformance 🧊️volume-schema 🎭️style-schema 🎭️style-scales 🔭️multiview-coverage 🪞️representation-copied 🧊️volumes-rules 🧊️volumes-connected 🌡️catalog-physics 🧊️model-catalog 🧊️three-views react/📚️catalog-loading react/🔎️search-filter-sort react/🗜️catalog-payload react/⭐️collections-favorites react/🏷️tag-titles
shards=()
for dir in ${K:h:h:h:h:h:h:h}/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️catalog-silhouette-shard-*(N); do shards+=("${dir:t}"); done
python3 "$K/slot.py" $BUN "$K/shards-of.ts" | while read sweep numbers; do
  [[ $sweep == catalog-silhouette ]] && continue
  for n in ${=numbers}; do shards+=("🧊️$sweep-shard-$n"); done
done
"$K/run-suites.sh" long long 🧊️catalog-silhouette "${shards[@]}"
echo ALLDONE >> "$K/🗑️generated/integration/summary.txt"
