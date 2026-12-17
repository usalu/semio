#!/usr/bin/env bash
# Re-applies what the fleet provisioning does for the store mount and the inotify limits on g1-m04 (SteamOS): the update of 2026-12-09 reset /etc/fstab and /etc/sysctl.d.
# Usage: sudo bash afl14-remount.sh [--plan]     Idempotent. Changes only /etc/fstab (one line), /etc/sysctl.d/90-semio-fleet.conf, /etc/atomic-update.conf.d/semio-fleet.conf, the mount point and the mount itself.
# It never stops, restarts or reloads the replica service; the daemon notices the mount by itself. No secrets are involved: the lines come from `repo ... topology mount-plan`.
set -euo pipefail
WORKER_USER=${SUDO_USER:-deck}
GROUP_ID=g1
WORKTREE=$(getent passwd "$WORKER_USER" | cut -d: -f6)/semio
TOPOLOGY="$WORKTREE/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/📜️script.ts"
REPO=$(getent passwd "$WORKER_USER" | cut -d: -f6)/.local/bin/repo
PLAN=0; [ "${1:-}" != --plan ] || PLAN=1
say() { printf '[afl14-remount] %s\n' "$*"; }
fail() { printf '[afl14-remount] ERROR: %s\n' "$*" >&2; exit 1; }
[ "$(id -u)" = 0 ] || exec sudo bash "$0" "$@"
[ -x "$REPO" ] && [ -f "$TOPOLOGY" ] || fail "repo launcher or topology script missing: $REPO $TOPOLOGY"
plan() { sudo -u "$WORKER_USER" -H env "SEMIO_WORKSPACE_ROOT=$WORKTREE" "$REPO" "$TOPOLOGY" mount-plan --group "$GROUP_ID" --platform linux --part "$1" 2>/dev/null; }
FSTAB_LINE=$(plan fstab); SYSCTL_PATH=$(plan sysctl-path); SYSCTL_TEXT=$(plan sysctl)
[ -n "$FSTAB_LINE" ] && [ -n "$SYSCTL_PATH" ] && [ -n "$SYSCTL_TEXT" ] || fail "mount-plan answered nothing: is the store of $GROUP_ID announced (avahi, _semio-fleet._tcp)? Set SEMIO_FLEET_GROUP=$GROUP_ID SEMIO_FLEET_STORE_ADDRESS=<address> and run again"
[ "$(printf '%s\n' "$FSTAB_LINE" | wc -l)" = 1 ] || fail "expected one fstab line, got: $FSTAB_LINE"
read -r NFS_SOURCE MOUNT_POINT _ <<< "$FSTAB_LINE"
[ "$SYSCTL_PATH" = /etc/sysctl.d/90-semio-fleet.conf ] || fail "unexpected sysctl target: $SYSCTL_PATH"
say "fstab line:   $FSTAB_LINE"
say "sysctl file:  $SYSCTL_PATH"
[ "$PLAN" = 0 ] || { say "plan only: nothing changed"; exit 0; }
command -v mount.nfs >/dev/null || fail "mount.nfs (nfs-utils) is missing"
HOST=${NFS_SOURCE%%:*}
timeout 5 bash -c "exec 3<>/dev/tcp/$HOST/2049" 2>/dev/null || fail "the store server $HOST does not answer on TCP 2049 (the machine must be on the same network as g1-server)"

if [ -f "$SYSCTL_PATH" ] && [ "$(cat "$SYSCTL_PATH")" = "$SYSCTL_TEXT" ]; then say "unchanged $SYSCTL_PATH"; else printf '%s\n' "$SYSCTL_TEXT" > "$SYSCTL_PATH"; chmod 644 "$SYSCTL_PATH"; say "wrote $SYSCTL_PATH"; fi
sysctl -p "$SYSCTL_PATH" >/dev/null || fail "sysctl could not apply $SYSCTL_PATH"
while IFS='=' read -r key wanted; do
  [ -n "$key" ] || continue
  [ "$(sysctl -n "$key")" -ge "$wanted" ] || fail "$key is $(sysctl -n "$key"), below $wanted"
  say "$key = $(sysctl -n "$key")"
done < "$SYSCTL_PATH"

mkdir -p "$MOUNT_POINT"
FOREIGN=$(awk -v mp="$MOUNT_POINT" -v src="$NFS_SOURCE" '$1 !~ /^#/ && $2==mp && $1!=src' /etc/fstab)
[ -z "$FOREIGN" ] || fail "/etc/fstab already mounts another source at $MOUNT_POINT: $FOREIGN"
if grep -qxF "$FSTAB_LINE" /etc/fstab; then say "unchanged /etc/fstab"; else
  [ -f /etc/fstab.afl14.bak ] || cp -p /etc/fstab /etc/fstab.afl14.bak
  TMP=$(mktemp)
  awk -v mp="$MOUNT_POINT" -v src="$NFS_SOURCE" '!($1 !~ /^#/ && $2==mp && $1==src)' /etc/fstab > "$TMP"
  printf '%s\n' "$FSTAB_LINE" >> "$TMP"
  cat "$TMP" > /etc/fstab; rm -f "$TMP"
  say "set in /etc/fstab (backup /etc/fstab.afl14.bak)"
fi

KEEP=/etc/atomic-update.conf.d/semio-fleet.conf
KEEP_TEXT=$(printf '%s\n' '# SteamOS atomic updates reset /etc; keep what the semio fleet provisioning needs (the update of 2026-12-09 removed both).' /etc/fstab "$SYSCTL_PATH")
if [ -d /etc/atomic-update.conf.d ]; then
  if [ -f "$KEEP" ] && [ "$(cat "$KEEP")" = "$KEEP_TEXT" ]; then say "unchanged $KEEP"; else printf '%s\n' "$KEEP_TEXT" > "$KEEP"; say "wrote $KEEP so that the next SteamOS update keeps them"; fi
fi

systemctl daemon-reload
if mountpoint -q "$MOUNT_POINT"; then say "already mounted $MOUNT_POINT"; else mount "$MOUNT_POINT"; say "mounted $MOUNT_POINT"; fi
mountpoint -q "$MOUNT_POINT" || fail "$MOUNT_POINT is not a mount point"
findmnt -no SOURCE,FSTYPE,OPTIONS "$MOUNT_POINT"
ls "$MOUNT_POINT/v1" >/dev/null || fail "$MOUNT_POINT/v1 cannot be listed"
say "mounted. The replica service was not touched; verify as $WORKER_USER (see afl14-fleet-resync.md, section Post-mount checks):"
say "  repo replica status   |   repo $TOPOLOGY preflight   |   repo replica conflicts"
