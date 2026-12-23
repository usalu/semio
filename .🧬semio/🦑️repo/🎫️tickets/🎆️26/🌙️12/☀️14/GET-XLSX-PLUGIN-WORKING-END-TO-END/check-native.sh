#!/bin/zsh
# 🔁️ One native keep-going check of every XLSX crate and test target; prints only errors. Usage: check-native.sh <stage> <overlay> [name]   Env: PACKAGES=<list file in this folder>, OWN=<build folder name>, JOBS=3
T=${0:A:h}; name=${3:-check}
packages=(${(f)"$(sed -n 's/^    "\(.*\)",*$/\1/p' "$T/${PACKAGES:-xlsx-packages.txt}" 2>/dev/null)"})
args=(); for p in $packages; do args+=(-p $p); done
JOBS=${JOBS:-3} "$T/xlsx-native.sh" $name "$1" "$2" check --keep-going --tests $args; code=$?
grep -A7 -E '^error(\[|:)' "$T/🗑️generated/laws-$name.log" | grep -vE '^ *\|? *$|^--' | cut -c1-330 | head -${LINES_MAX:-90}
exit $code
