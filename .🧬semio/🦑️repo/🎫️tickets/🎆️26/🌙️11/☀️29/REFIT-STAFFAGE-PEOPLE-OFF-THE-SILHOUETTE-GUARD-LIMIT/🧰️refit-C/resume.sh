#!/bin/zsh
# ⏯️ What is left of the closing pass since the host ran out of memory on 2026-12-10 (fseventsd held 13 GB, the queue admitted nothing), one stage per call, each as one request of the memory queue: resume.sh land takes the pending ops of `ops-next/` into `ops/` and runs trial and write of `worker-with-jackhammer` and `traveller-with-rolling-suitcase` (`lands.sh`, which refuses unless gate, guard, `validateAsset`, sweep and check CLI are clean); resume.sh matrix runs the matrix of every person of `people.txt` that `$GEN/final/matrix.txt` does not hold with the digest of its catalog file of this moment; resume.sh suites runs `🧊️model-catalog` for the people of `people.txt` and the whole-catalog `🧊️catalog-silhouette` (`suites.sh`).
source "${0:A:h}/env.sh"
mkdir -p "$GEN/log"; cd "$R"
case "$1" in
  land)
    for a in worker-with-jackhammer traveller-with-rolling-suitcase; do [[ -f "$X/ops-next/$a.json" ]] && mv "$X/ops-next/$a.json" "$X/ops/$a.json"; done
    repo capacity run --memory=1000 -- zsh "$X/lands.sh" worker-with-jackhammer traveller-with-rolling-suitcase 2>&1 | tee "$GEN/log/resume-land.log" | grep -v "^\[capacity\]" ;;
  matrix)
    todo=()
    for a in $(cat "$X/people.txt"); do grep -qs "^$a: matrix exit 0 .*sha-256 $(shasum -a 256 < "$(ls "$C"/*/"$a"/🔣️.json)" | cut -c1-16)" "$GEN/final/matrix.txt" || todo+=("$a"); done
    (( $#todo )) && repo capacity run --memory=800 -- zsh "$X/matrix.sh" $todo 2>&1 | tee "$GEN/log/resume-matrix.log" | grep -v "^\[capacity\]" ;;
  suites)
    repo capacity run --memory=2500 -- zsh "$X/suites.sh" model-catalog catalog-silhouette 2>&1 | tee "$GEN/log/resume-suites.log" | grep -v "^\[capacity\]" ;;
  *) echo "resume.sh land | matrix | suites" ;;
esac
