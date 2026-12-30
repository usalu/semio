#!/bin/sh
# usage: fleet-rust-verdicts.sh test|cargo   (from the checkout root). Runs the five workspaces in the agreed order through one-fleet-run.py.
dir=$(dirname "$0")
out="$dir/🗑️generated"
plugins='✏️s/🔌️plugins'
one() {
  log="$out/verdict-$mode-$1.log"
  echo "$(date -u +%FT%TZ) start $mode $1"
  if [ "$mode" = test ]; then
    python3 "$dir/one-fleet-run.py" --minutes=45 --seconds=1800 test-file --json -- "$2" >"$log" 2>&1
  else
    python3 "$dir/one-fleet-run.py" --minutes=30 --seconds=3600 cargo check -- "$2" >"$log" 2>&1
  fi
  echo "$(date -u +%FT%TZ) end $mode $1 rc=$? $(tail -1 "$log" | cut -c1-200)"
}
mode=$1
if [ "$mode" = test ]; then
  one kernel '🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🧪️tests/🔬️drawing-kernel/🦀️.rs'
  one draw "$plugins/🌊️flow/🧩️extensions/🖍️draw/🧪️tests/🔬️unit/🦀️.rs"
  one brep "$plugins/🌊️flow/🧩️extensions/📐️brep/🧪️tests/🔬️unit/🦀️.rs"
  one generation2d '✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🖼️generation2d-example-export/🦀️.rs'
  one generation3d "$plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🧪️tests/🔬️host-laws/🦀️.rs"
else
  one draw "$plugins/🌊️flow/🧩️extensions/🖍️draw"
  one brep "$plugins/🌊️flow/🧩️extensions/📐️brep"
  one generation2d "$plugins/🌀️procedural/🗿️artifacts/🌀️generation2d"
  one generation3d "$plugins/🌀️procedural/🗿️artifacts/🧊️generation3d"
fi
