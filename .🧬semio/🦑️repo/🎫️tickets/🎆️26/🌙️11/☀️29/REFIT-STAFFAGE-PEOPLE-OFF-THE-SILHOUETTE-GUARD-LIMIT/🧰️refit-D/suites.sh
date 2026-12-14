#!/bin/zsh
# 🧪️ The official suites of the closing proof: suites.sh <repo|native> <name>… runs `🧊️model-catalog` narrowed to the 34 people of `people.txt` (`SEMIO_STAFFAGE_MODEL_ASSETS`) or `🧊️catalog-silhouette` over the whole catalog, `repo` through the suite runner of the repo (`repo test-file --level=long`, since the scenarios over the whole catalog are long ones; which asks the memory queue itself), `native` through `adapter.ts`, which runs the subject and the oracle of every scenario of the case with the pinned bun (inside the grant of its caller: the fallback of the brief when the suite runner fails before a result). Each run writes `$GEN/final/suite-<name>-<route>.log` and one line into `$GEN/final/suites.txt`, with the digest of the 34 files before and after so a file that changed under the suite shows.
source "${0:A:h}/env.sh"
route="$1"; shift; mkdir -p "$GEN/final"; cd "$R"
sum() { for a in $(cat "$D/people.txt"); do shasum -a 256 < "$C/👤️humans/$a/🔣️.json"; done | shasum -a 256 | cut -c1-16; }
for n in "$@"; do
  s=$(date +%s); log="$GEN/final/suite-$n-$route.log"; h="$(sum)"; only=""
  [[ $n == model-catalog ]] && only="$(paste -sd, "$D/people.txt")"
  if [[ $route == repo ]]; then SEMIO_STAFFAGE_MODEL_ASSETS="$only" repo test-file --language=en --level=long -- "$S/🧪️tests/🧊️$n/🟦️.ts" > "$log" 2>&1; r=$?
  else (cd "$S/📦️packages/🟦️typescript" && SEMIO_STAFFAGE_MODEL_ASSETS="$only" timeout 7000 "$B" "$D/adapter.ts" "$n") > "$log" 2>&1; r=$?; fi
  echo "$(date +%F\ %H:%M) 🧊️$n ($route) exit $r ($(( $(date +%s)-s )) s) people $h -> $(sum) $(sed -E 's/\x1b\[[0-9;]*m//g' "$log" | grep -E '^scenario |^adapter |^test-file: ' | tr -s ' ' | tr '\n' ';')" | tee -a "$GEN/final/suites.txt"
done
