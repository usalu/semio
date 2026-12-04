#!/bin/bash
set -euo pipefail

ticket_dir="$(cd "$(dirname "$0")" && pwd -P)"
generated_dir="$ticket_dir/🗑️generated"
kit_dir="$generated_dir/kit"
mount_point=/Volumes/semio-kit
group=g1
origin=g1-m18
account="$(id -un)"

mkdir -p "$generated_dir"
exec > >(tee "$generated_dir/terminal-m18.log") 2>&1
trap 'printf "%s\n" "$?" > "$generated_dir/terminal-m18.exit"' EXIT

server=semio-g1-server.local
/usr/bin/showmount -e "$server" | awk '$1 == "/Users/Shared/semio-store" { found = 1 } END { exit !found }'
if [ ! -f "$kit_dir/SHA256SUMS" ]; then
  sudo mkdir "$mount_point"
  unmount_kit() {
    if /sbin/mount | grep -Fq " on $mount_point ("; then
      sudo /sbin/umount "$mount_point"
    fi
    if [ -d "$mount_point" ]; then
      sudo rmdir "$mount_point"
    fi
  }
  trap 'result=$?; unmount_kit; printf "%s\n" "$result" > "$generated_dir/terminal-m18.exit"' EXIT
  sudo /sbin/mount -t nfs -o ro,resvport,nolocks "$server:/Users/Shared/semio-store" "$mount_point"
  if [ -e "$mount_point/v1/origins/$origin" ]; then
    printf 'The fleet already has an origin named %s.\n' "$origin" >&2
    exit 1
  fi
  mkdir "$kit_dir"
  cp -R "$mount_point/v1/bootstrap/kit/topology" "$kit_dir/"
  cp "$mount_point/v1/bootstrap/kit/SHA256SUMS" "$kit_dir/"
  unmount_kit
  trap 'printf "%s\n" "$?" > "$generated_dir/terminal-m18.exit"' EXIT
fi
(cd "$kit_dir" && shasum -a 256 -c SHA256SUMS)

export SEMIO_LANGUAGE=en SEMIO_FLEET_GROUP="$group"
provision_script=("$kit_dir"/topology/🥾*/🐚*.sh)
workspace="$(cd "$ticket_dir/../../../../../../.." && pwd -P)"
launcher="$HOME/.local/share/semio/launcher/bin/repo"
replica_script=("$workspace"/🧰*/🛍*/🦑*/🔨*/🤝*/🔁*/📜*.ts)
sudo -v
test -d /Volumes/semio-store/v1/origins/g1-server
test ! -e "/Volumes/semio-store/v1/origins/$origin/fleet-auth.json"
if [ ! -f "$generated_dir/checkout-reviewed" ]; then
  (cd "$workspace" && "$launcher" "${replica_script[0]}" join --adopt --dry-run --group "$group" --origin "$origin" --store /Volumes/semio-store) 2>&1 | tee "$generated_dir/plan-m18.log"
fi
printf 'Plan completed. Waiting for the plan review.\n'
touch "$generated_dir/plan-m18.done"
for ((attempt=0; attempt<120; attempt++)); do
  if [ -f "$generated_dir/provision-m18.approved" ]; then
    sudo -E /bin/bash "${provision_script[0]}" "$group" "$origin" --user "$account" 2>&1 | tee "$generated_dir/provision.log"
    exit
  fi
  sleep 5
done
printf 'Plan review window elapsed.\n'
