#!/bin/sh
# usage: gate-real-prepare.sh ; lays the source folder of semio-framework-pack-json-member-index and its two dependants (a crate root without an inline module: the closure on live does not see a #[path] beside one) from live and uploads it for the good and the broken set; no worker. The crate is given, so the slow Rust graph is not read; the lock of 🧰️framework carried a job on g1-m21 on 31 December, 05:08.
T="$(cd "$(dirname "$0")" && pwd)"; cd "${T%/.🧬semio/*}" || exit 9; G="$T/🗑️generated/gate-real-prepare.log"; J='🧰️framework/🔨️modules/🎒️pack/🔤️json'
C="{\"name\":\"semio-framework-pack-json-member-index\",\"directory\":\"$J/🧮️parser-and-grammar-cursor/🗂️member-index/📦️packages/🦀️rust\",\"workspace\":\"🧰️framework/Cargo.toml\",\"dependencies\":4,\"dependents\":[\"semio-framework-pack-json\",\"semio-framework-pack-json-core\"],\"compiled\":3}"
go() { /usr/bin/time -p nice -n 5 repo --language=en tools exec bun -- "$T/gate-real-run.ts" --worker=g1-m21 "$@" >> "$G" 2>&1; r=$?; echo "$(date +%T) $1 $2 EXIT $r" | tee -a "$G"; return $r; }
: > "$G"; go --case=good --prepare "--given=$C" || exit 1; go --case=good --upload || exit 1; go --case=broken --upload
