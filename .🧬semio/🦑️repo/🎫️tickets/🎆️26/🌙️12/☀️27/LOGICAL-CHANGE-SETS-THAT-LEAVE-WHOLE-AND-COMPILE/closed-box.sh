#!/bin/sh
# 🔐️ closed-box.sh <box folder> <command> <argument>...: runs a command to which the kernel refuses every write, rename and removal outside <box folder> (macOS sandbox, inherited by every child), every signal to a process outside the box, the network, and mounting and unmounting, and the programs that attach or detach disks or steer services (`mount` may only list). HOME, TMPDIR and the short folder ~/.l are the box's own. Refuses to start when a trial write outside the box is not refused.
[ -x /usr/bin/sandbox-exec ] || { echo "no lock on this system, nothing ran"; exit 9; }
mkdir -p "$1/home/.l" "$1/tmp" && B=$(cd "$1" && pwd -P) || exit 9; shift
case "$B" in /private/tmp/claude-*/scratchpad/*) ;; *) echo "the box must lie in the scratchpad, nothing ran"; exit 9;; esac
P="(version 1)(allow default)(deny network*)(deny file-write*)(allow file-write* (subpath \"$B\") (literal \"/dev/null\") (literal \"/dev/dtracehelper\") (literal \"/dev/tty\"))(deny file-mount file-unmount)(deny signal)(allow signal (target same-sandbox))(deny process-exec (literal \"/usr/bin/hdiutil\") (literal \"/usr/sbin/diskutil\") (literal \"/sbin/umount\") (literal \"/bin/launchctl\") (literal \"/usr/bin/killall\") (literal \"/usr/bin/pkill\"))"
T="$HOME/.closed-box-trial-$$"
if /usr/bin/sandbox-exec -p "$P" /usr/bin/touch "$T" 2>/dev/null || [ -e "$T" ]; then rm -f "$T"; echo "the lock does not hold, nothing ran"; exit 9; fi
exec /usr/bin/env -i PATH="$PATH" HOME="$B/home" TMPDIR="$B/tmp" USER="$USER" LANG=en_US.UTF-8 BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_REPO_SELF_REINSTALL=off SEMIO_HOST_CAPACITY_DIRECTORY="$B/home/ledger" SEMIO_MACHINE_STATE_DIRECTORY="$B/home/machine" /usr/bin/sandbox-exec -p "$P" "$@"
