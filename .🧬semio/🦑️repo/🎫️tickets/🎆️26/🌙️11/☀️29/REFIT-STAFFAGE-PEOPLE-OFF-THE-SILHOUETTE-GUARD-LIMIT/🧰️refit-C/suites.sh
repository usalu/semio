#!/bin/zsh
# 🧪️ The official suites of the closing proof through the suite runner of the repo (`repo test-file`, the route of each suite's own target), inside the grant of its caller: suites.sh model-catalog runs `🧊️model-catalog` narrowed to the people of `people.txt` (`SEMIO_STAFFAGE_MODEL_ASSETS`), suites.sh catalog-silhouette runs `🧊️catalog-silhouette` over the whole catalog; each writes `$GEN/final/suite-<name>.log` and one line into `$GEN/final/suites.txt`.
source "${0:A:h}/env.sh"
mkdir -p "$GEN/final"; cd "$R"
for n in "$@"; do
  s=$(date +%s); log="$GEN/final/suite-$n.log"
  if [[ $n == model-catalog ]]; then SEMIO_STAFFAGE_MODEL_ASSETS="$(paste -sd, "$X/people.txt")" repo test-file --language=en -- "$S/🧪️tests/🧊️model-catalog/🟦️.ts" > "$log" 2>&1
  else repo test-file --language=en -- "$S/🧪️tests/🧊️$n/🟦️.ts" > "$log" 2>&1; fi
  echo "$(date +%F\ %H:%M) 🧊️$n exit $? ($(( $(date +%s)-s )) s) $(sed -E 's/\x1b\[[0-9;]*m//g' "$log" | grep -E '^ *(Test Files|Tests) ' | tr -s ' ' | tr '\n' ';')" | tee -a "$GEN/final/suites.txt"
done
