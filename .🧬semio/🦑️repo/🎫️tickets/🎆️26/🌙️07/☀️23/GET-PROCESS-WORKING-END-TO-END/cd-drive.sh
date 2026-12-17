#!/bin/zsh
# 🧱️ Sequential contribution-delivery verification with ENOSPC retry (up to 6 per target, waits for >= 8 GiB free). Log lines: 🗑️generated/cd-drive.txt
T=${0:A:h}; R=${T:h:h:h:h:h:h:h}; G=$T/🗑️generated; X=$R/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d
export SEMIO_LANGUAGE=en RUST_MIN_STACK=67108864 RUST_TEST_THREADS=1
free() { df -k $R/.cache/b/r/m | awk 'NR==2{print int($4/1048576)}'; }
run() { local name=$1 dir=$2; shift 2
  for n in 1 2 3 4 5 6; do
    while [ "$(free)" -lt 8 ]; do sleep 30; done
    ( cd "$dir" && repo cargo --store=shared --configuration=prototype --parallelism=2 -- test --no-fail-fast "$@" ) > $G/cd-$name-$n.txt 2>&1
    s=$?
    echo "$name try=$n status=$s $(date +%T)" >> $G/cd-drive.txt
    grep -q "No space left on device" $G/cd-$name-$n.txt || return
  done; }
run editor_unit "$X" --test process3d_editor_unit
run panels_workshop "$X" --test process3d_panels_workshop
run undo_latency "$X" --test process3d_undo_latency
run plugin_crates "$R" -p semio-plugin-host-configuration -p semio-plugin-decl-emission
echo "ALL DONE $(date +%T)" >> $G/cd-drive.txt
