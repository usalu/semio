#!/bin/zsh
# 📋️ The file list of one stage exactly as stage-types-7.sh builds it, with the seconds of each step; writes only below 🗑️generated/k27 and the machine's importer index. usage: zsh types-kept-list.sh <stage name>
zmodload zsh/datetime; T=${0:A:h}; R=$HOME/Documents/semio; stage=$HOME/.local/share/semio/$1; G=$T/🗑️generated/k27; list=$G/$1.list; cd $R || exit 2
t0=$EPOCHREALTIME
: > $list; : > $list.known
(cd "$stage/tree" && find . -type f ! -name '._*' | sed 's#^\./##') | while read -r f; do [ -f "$R/$f" ] && echo "$f" >> $list.known; case "$f" in *.d.ts|*.d.mts) ;; *.ts|*.tsx|*.mts) echo "$f" >> $list;; esac; done
grep -E '\.json$' $list.known | while read -r f; do for d in "$(dirname "$f")" "$(dirname "$(dirname "$f")")"; do find "$d" -maxdepth 1 -type f \( -name '*.ts' -o -name '*.tsx' -o -name '*.mts' \) -exec grep -lF "$(basename "$f")" {} + < /dev/null; done; done | grep -vE '\.d\.m?ts$' >> $list
t1=$EPOCHREALTIME
known=("${(@f)$(grep -E '\.(ts|tsx|mts|mjs)$' $list.known)}")
[ -n "$known[1]" ] && repo typecheck --dry-run --language=en -- $known > $list.plan 2> $list.why
t2=$EPOCHREALTIME
sed -nE 's/^(importer|touched)  //p' $list.plan | grep -E '\.(ts|tsx|mts)$' | grep -vE '\.d\.m?ts$' >> $list; sort -u -o $list $list
printf 'own files %.1f s, importers (repo typecheck --dry-run) %.1f s, %d files\n' $((t1-t0)) $((t2-t1)) $(wc -l < $list)
