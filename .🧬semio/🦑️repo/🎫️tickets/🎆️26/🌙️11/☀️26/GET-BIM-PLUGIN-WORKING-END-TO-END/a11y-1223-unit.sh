#!/bin/sh
# Runs named Vitest files of one project; usage from the repository root: sh a11y-1223-unit.sh renderer|styling|ui <file filter>...
case "$1" in
  renderer) project=🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/📦️packages/🟦️typescript ;;
  styling) project=🧰️framework/🔨️modules/🖱️ui/🎨️styling/📦️packages/🟦️typescript ;;
  ui) project=🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript ;;
esac
shift
exec repo tools exec --light bun -- "$(cd "$(dirname "$0")" && pwd)/browser-acceptance/unit.ts" "$project" "$@"
