#!/bin/zsh
# usage: repeat-acceptance.sh <origin> <locale> <count> <fresh output root>
set -u
serve=$1 locale=$2 count=$3 out=$4
root=${0:A:h}; while [[ ! -d "$root/.git" ]]; do root=${root:h}; done
export PLAYWRIGHT_BROWSERS_PATH="$root/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright"
mkdir -p "$out"
cd "$root/✏️s/🔌️plugins/🖍️draw/📦️packages/🟦️typescript" || exit 2
failed=0
for i in {1..$count}; do
  if repo ./📜️script.ts browser-acceptance --serve "$serve" --locale "$locale" --output "$out/$locale-$i" > "$out/$locale-$i.log" 2>&1
  then print "$locale $i pass"
  else failed=$((failed+1)); print "$locale $i FAIL"; grep -hE "refused|interactive-job|panic|Error" "$out/$locale-$i.log" "$out/$locale-$i/report.json" 2>/dev/null | cut -c1-600 | head -8
  fi
done
print "$locale: $failed of $count failed"
exit $((failed>0))
