#!/bin/zsh
# ▶️ Runs test programs that are already built, without Cargo (little memory, so the warden has no reason to cancel them), each from its package folder like `cargo test` does. Usage: run-built.sh <name> <overlay> <minutes back> [program filter] [test filter...]   Env: OWN=xlsx-merged, ALLOW_OLD=1 to run a program older than its sources (else exit 3); exit 4 when no test ran   Log: 🗑️generated/laws-<name>.log
T=${0:A:h}; name=$1; overlay=$2; minutes=$3; filter=${4:-.}; shift 4 2>/dev/null || shift $#
out="$T/🗑️generated"; L="$out/laws-$name.log"; B=/Users/ueli/Documents/semio/.cache/b/tmp/${OWN:-xlsx-merged}/build/debug/build
export RUST_MIN_STACK=67108864 SEMIO_BUILD_MODE=prototype SEMIO_LANGUAGE=en SEMIO_WORKSPACE_ROOT=/Users/ueli/Documents/semio
: > "$L"; echo "SUITE $name START $(date +%T) built programs" | tee -a "$out/laws-status.txt"; worst=0
typeset -A roots; for m in ${(f)"$(find "$overlay/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx" -name Cargo.toml -path '*packages*')"}; do n=$(sed -n 's/^name = "\(semio[^"]*\)"/\1/p' "$m" | head -1); [ -n "$n" ] && roots[$n]=${m:h}; done
for p in ${(f)"$(find $B -type f -perm +111 -path '*/out/*' -size +1M -mmin -$minutes ! -name '*.dylib' ! -name 'build*script*' -exec stat -f '%m %N' {} + | sort -rn | cut -d' ' -f2- | awk '{k=$0; sub(/\/[0-9a-f]+\/out\//,"/",k); sub(/-[0-9a-f]+$/,"",k); if(!seen[k]++) print}' | grep -E "$filter" | sort)"}; do
  package=${${p#$B/}%%/*}; cd "${roots[$package]:-$overlay}" || continue
  built=$(stat -f '%Sm' -t '%T' "$p"); newer=""
  [ -f "$p.d" ] && newer=$(python3 -I -c 'import glob,os,re,sys
units=glob.glob(glob.escape(os.path.dirname(os.path.dirname(os.path.dirname(sys.argv[1]))))+"/*/out/*.d")
sources={s.replace("\\ "," ") for d in units for s in re.split(r"(?<!\\) ",open(d,encoding="utf-8").read().split("\n")[0].partition(": ")[2]) if s.endswith(".rs")}
late=[f for f in (os.path.join(sys.argv[2],s) for s in sources) if "/.cache/" not in f and os.path.exists(f) and os.path.getmtime(f)>os.path.getmtime(sys.argv[1])]
print(late[0] if late else "",end="")' "$p" "$overlay/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
  if [ -n "$newer" ] && [ "${ALLOW_OLD:-0}" != 1 ]; then echo "     REFUSED $package (/out/${p:t}) built $built is older than ${newer#$overlay/}" | tee -a "$L"; worst=3; continue; fi
  echo "     Running $package (/out/${p:t}) built $built" >> "$L"; "$p" "$@" >> "$L" 2>&1 || { [ $worst -eq 3 ] || worst=101; }
done
ran=$(grep -a '^test result' "$L" | awk '{n+=$4+$6} END {print n+0}'); [ $worst -eq 0 ] && [ "$ran" -eq 0 ] && { echo "     NO TEST RAN: program filter '$filter', $minutes minutes back, test filter '$*'" | tee -a "$L"; worst=4; }
echo "SUITE $name EXIT $worst $(date +%T)" | tee -a "$out/laws-status.txt"
grep '^test result' "$L" | awk '{p+=$4; f+=$6; i+=$8} END {print p+0" passed, "f+0" failed, "i+0" ignored"}'
exit $worst
