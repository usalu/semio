#!/bin/sh
# 🏠 One heavy job for goofy houses in ONE capacity grant: `repo capacity run --memory=1500 --cpu=1 -- sh houses-job.sh "<look flags>" <slug>…` renews the bone frames of the houses, writes their renditions and looks at each, one house and one scale per process.
here="$(cd "$(dirname "$0")" && pwd)"
flags="$1"
shift
for slug in "$@"; do
  repo tools exec --light bun -- "$here/frames.ts" "🏠️houses/$slug" | tail -n 1
  (cd "$here" && python3 "$slug.py" | grep -v bounds)
done
sh "$here/houses-look.sh" "$flags" "$@"
