set -euo pipefail
[[ $(uname -s) = Linux && $(uname -m) = aarch64 && $(id -un) = vscode ]]
repo --lang=en capacity status --json | python3 -c '
import json,sys
from pathlib import Path
sample=json.load(sys.stdin)
host=sample["host"]
evaluation=sample["evaluation"]
current=Path("/sys/fs/cgroup/memory.current")
print("SEMIO_GUEST_CAPACITY "+json.dumps({"availableMiB":host["availableMegabytes"],"visibleMiB":host["totalMegabytes"],"floorMiB":evaluation["floorMegabytes"],"headroomMiB":evaluation["headroomMegabytes"],"reachableMiB":evaluation["reachableMegabytes"],"containerMiB":int(current.read_text())//1048576 if current.is_file() else None}))
'
probe_root=$(mktemp -d "$HOME/.semio-rustup-proof.XXXXXX")
writer=
cleanup() {
  if [[ -n $writer ]]; then
    kill -TERM "$writer" 2>/dev/null || true
    wait "$writer" || true
  fi
  rm -rf -- "$probe_root"
}
trap cleanup EXIT
rustup_binary="$CARGO_HOME/bin/rustup"
test -f "$rustup_binary"
test "$(RUSTUP_AUTO_INSTALL=0 "$rustup_binary" --version 2>/dev/null | cut -d ' ' -f 2)" = 1.29.0
export RUSTUP_HOME="$probe_root/rustup" CARGO_HOME="$probe_root/cargo"
unset RUSTUP_TOOLCHAIN
mkdir -p "$RUSTUP_HOME"
PINS_FILE="$probe_root/policy"
printf '%s\n' "$RUSTUP_ATTEMPT_POLICY" > "$PINS_FILE"
toolchain=nightly-2026-07-20-aarch64-unknown-linux-gnu
prefix=$(pin_field "$RUSTUP_ATTEMPT_POLICY" attemptPrefix)
marker="$RUSTUP_HOME/$prefix$toolchain"
partial="$RUSTUP_HOME/toolchains/$toolchain"
other="$RUSTUP_HOME/toolchains/workspace-unrelated"
mkdir -p "$other"
log() { printf '%s\n' "$*" >&2; }
rustup() {
  if [[ $1 == toolchain && $2 == install ]]; then
    test "$(cat "$marker")" = "$toolchain"
    if [[ $attempt == interrupted ]]; then
      mkdir "$partial"
      printf '%s\n' 'Process-interrupted test component' > "$partial/component"
      sleep 30 &
      sleeper=$!
      trap 'kill -TERM "$sleeper" 2>/dev/null || true; wait "$sleeper" || true; exit 143' TERM
      touch "$probe_root/interrupted"
      wait "$sleeper"
      exit 1
    fi
    test ! -e "$partial" && test -d "$other"
    return 0
  fi
  "$rustup_binary" "$@"
}
attempt=interrupted
(trap - EXIT; install_rustup_toolchain_with_receipt) &
writer=$!
for check in {1..300}; do
  if [[ -f $probe_root/interrupted ]]; then break; fi
  kill -0 "$writer"
  sleep 0.05
done
test -f "$probe_root/interrupted"
kill -TERM "$writer"
result=0
wait "$writer" || result=$?
writer=
test "$result" = 143
test -f "$partial/component" && test -f "$marker"
attempt=resume
install_rustup_toolchain_with_receipt
test ! -e "$marker" && test ! -e "$partial" && test -d "$other"
echo SEMIO_DEVCONTAINER_LINUX_RUSTUP_PROVIDER_PASS
