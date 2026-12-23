#!/bin/sh
# 🧪️ Forms TypeScript tests without the graph or the build queue, one process per file: ts-tests.sh [<log-name> [<repo-relative test file>...]]; without files it runs every forms suite that registers tests. Logs: 🗑️generated/ts/<log-name>/<n>.log
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../../../../../../.." && pwd); cd "$root" || exit 2
name=${1:-all}; [ $# -gt 0 ] && shift
s='✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any'
[ $# -gt 0 ] || set -- "$s/🚪️io/📝️text/🧪️tests/🔣️schemas/🟦️.ts" "$s/🧬️schema/🧪️tests/🪶️consumers/🟦️.ts" "$s/🚪️io/💾️binary/🧬️mutations/🧪️tests/🟦️.ts" "$s/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts" "$s/🚪️io/📝️text/📸️snapshot/🔣️json/🧪️tests/🔣️transport/🟦️.ts" "$s/🧬️schema/🧪️tests/🧪️change-block-field/🟦️.ts" "$s/📚️examples/🎬️demo/🧪️tests/🧩️example/🟦️.ts" "$s/🖼️assets/🧩️templates/🧪️tests/🟦️.ts" "$s/✏️editor/🎭️modes/📝️blueprint/🪟️windows/▶️try/🎚️config/🧪️tests/🔬️window/🟦️.ts"
out="$here/🗑️generated/ts/$name"; mkdir -p "$out"; rm -f "$out"/*.log
n=0; status=0
for file in "$@"; do
  n=$((n+1)); log="$out/$n.log"; echo "FILE $file" > "$log"
  python3 -I "$here/bounded.py" 300 repo tools exec --light bun -- test --timeout 60000 --preload "$here/ts-dom.ts" "./$file" >> "$log" 2>&1
  code=$?; [ $code = 0 ] || status=1
  pass=$(grep -E '^ *[0-9]+ pass' "$log" | tail -1 | tr -dc 0-9); fail=$(grep -E '^ *[0-9]+ fail' "$log" | tail -1 | tr -dc 0-9)
  echo "$n exit=$code pass=${pass:-none} fail=${fail:-none} $file"
done
exit $status
