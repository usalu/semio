#!/usr/bin/sh
set -eu
export PATH=/usr/sbin:/usr/bin:/sbin:/bin
mount() { /usr/bin/busybox mount "$@"; }
sync() { /usr/bin/busybox sync "$@"; }
mkdir() { /usr/bin/busybox mkdir "$@"; }
grep() { /usr/bin/busybox grep "$@"; }
chroot() { /usr/bin/busybox chroot "$@"; }
chown() { /usr/bin/busybox chown "$@"; }
stop() {
  code=$?
  if test "$code" -ne 0; then echo "SEMIO_LINUX_PRISTINE_FAILED $code"; fi
  sync
  /usr/bin/busybox poweroff -f
}
prepare_overlay_writes() {
  mkdir -p /private/cache /oci-root/workspaces/semio/.cache
  chown 1000:1000 /private/cache /oci-root/workspaces/semio
  mount --bind /private/cache /oci-root/workspaces/semio/.cache
  if test -n "$frozen" || test -f /oci-root/cold-release; then
    ui=/oci-root/workspaces/semio/🧰️framework/🔨️modules/🖱️ui
    mkdir -p "$ui/🎚️axes/🤖️generated" "$ui/🎨️styling/🔤️tokens"
    chown 1000:1000 "$ui/🎚️axes/🤖️generated" "$ui/🎨️styling/🔤️tokens"
  fi
}
trap stop EXIT
mount -t proc proc /proc
read -r bootline < /proc/cmdline
resume=
resume_docker=0
compiler_memory=
for word in $bootline; do
  case "$word" in
    semio.resume=*) resume=${word#semio.resume=} ;;
    semio.resume_docker=*) resume_docker=${word#semio.resume_docker=} ;;
    semio.compiler_memory=*) compiler_memory=${word#semio.compiler_memory=} ;;
  esac
done
mount -t sysfs sys /sys
mount -t devtmpfs dev /dev
test -L /dev/fd || /usr/bin/busybox ln -s /proc/self/fd /dev/fd
modprobe virtiofs
modprobe virtio_blk
modprobe overlay
modprobe squashfs
mkdir -p /source /private /modules
mount -t squashfs -o ro /dev/vdb /modules
mount --bind /modules/modules /usr/lib/modules
modprobe ext4
mount -t virtiofs -o ro checkout /source
test -r /source/Cargo.toml
grep -E ' /source ' /proc/mounts | grep -Eq ' ro(,| )'
case " $bootline " in
  *" semio.cold=audit "*)
    mount --bind /dev /oci-root/dev
    mount --bind /proc /oci-root/proc
    mkdir -p /oci-root/cold-view
    mount --bind /source /oci-root/cold-view
    frozen=$(/usr/bin/busybox cat /oci-root/cold-source-id)
    chroot /oci-root /usr/local/bin/node /cold-source-verify.mjs /cold-view /cold-source.json "$frozen"
    mount -t tmpfs -o size=32m tmpfs /private
    mkdir -p /private/top /private/work /oci-root/workspaces/semio
    mount -t overlay overlay -o lowerdir=/source,upperdir=/private/top,workdir=/private/work /oci-root/workspaces/semio
    prepare_overlay_writes
    chroot /oci-root /usr/sbin/runuser -u vscode -- /bin/sh -eu -c '
      cd /workspaces/semio
      test -w .cache
      test -w 🧰️framework/🔨️modules/🖱️ui/🎚️axes/🤖️generated
      test -w 🧰️framework/🔨️modules/🖱️ui/🎨️styling/🔤️tokens
    '
    echo SEMIO_LINUX_PRISTINE_OVERLAY_PASS
    chroot /oci-root /usr/sbin/runuser -u vscode -- /bin/sh -eu -c '
      cd /workspaces/semio
      exec /usr/local/bin/node --no-warnings --experimental-transform-types /cold-ui-verify.mjs
    '
    if test -x /oci-root/cold-pause-check; then
      chroot /oci-root /usr/sbin/runuser -u vscode -- /cold-pause-check pause --nocapture
      echo SEMIO_LINUX_PRISTINE_PAUSE_PASS
    fi
    echo SEMIO_LINUX_PRISTINE_AUDIT_PASS
    exit 0
    ;;
esac
if test -z "$resume" && test "$resume_docker" != 1; then
  mount --bind /dev /oci-root/dev
  chroot /oci-root /usr/sbin/mkfs.ext4 -q -F /dev/vda
  /usr/bin/busybox umount /oci-root/dev
fi
mount -t ext4 /dev/vda /private
frozen=
if test -r /oci-root/cold-source-id; then
  frozen=$(/usr/bin/busybox cat /oci-root/cold-source-id)
  printf '%s\n' "$frozen" | grep -Eq '^[a-f0-9]{64}$'
fi
case " $bootline " in
  *" semio.cold=install "*|*" semio.cold=docker "*)
    mkdir -p /private/ubuntu
    if test ! -f /private/ubuntu/.semio-guest-base-ready; then
      /usr/bin/busybox cp -a /oci-root/. /private/ubuntu/
      : > /private/ubuntu/.semio-guest-base-ready
    else
      /usr/bin/busybox cp -a /oci-root/cold-seed /oci-root/cold-isolate.mjs /oci-root/cold-host-checkout /private/ubuntu/
      if test -f /oci-root/cold-release; then
        /usr/bin/busybox cp -a /oci-root/cold-release /oci-root/cold-release-observation.mjs \
          /oci-root/cold-release-install.sh /oci-root/cold-release-overlay /private/ubuntu/
      fi
      if test -n "$frozen"; then
        /usr/bin/busybox cp -a /oci-root/cold-source.json /oci-root/cold-source-verify.mjs /private/ubuntu/
        if test -r /oci-root/cold-limits && test -r /oci-root/cold-limits-paths; then
          /usr/bin/busybox cp -a /oci-root/cold-limits /oci-root/cold-limits-paths /private/ubuntu/
        fi
      fi
      /usr/bin/busybox rm -f /private/ubuntu/cold-native/rooted-probe \
        /private/ubuntu/cold-devcontainer.tgz /private/ubuntu/cold-declared /private/ubuntu/cold-replay-hooks /private/ubuntu/cold-hook-bodies /private/ubuntu/cold-postcreate-only \
        /private/ubuntu/cold-repair-rustup /private/ubuntu/cold-rustup-provider /private/ubuntu/cold-f3d-provider.tar
      if test -x /oci-root/cold-docker; then
        /usr/bin/busybox cp -a /oci-root/cold-docker /private/ubuntu/cold-docker
        mkdir -p /private/ubuntu/cold-native
        /usr/bin/busybox cp -a /oci-root/cold-native/. /private/ubuntu/cold-native/
      fi
      if test -r /oci-root/cold-devcontainer.tgz; then
        /usr/bin/busybox cp -a /oci-root/cold-devcontainer.tgz /oci-root/cold-declared /private/ubuntu/
        for flag in cold-replay-hooks cold-hook-bodies cold-f3d-provider.tar; do
          if test -f "/oci-root/$flag"; then
            /usr/bin/busybox cp -a "/oci-root/$flag" /private/ubuntu/
          fi
        done
        if test -f /oci-root/cold-postcreate-only; then
          /usr/bin/busybox cp -a /oci-root/cold-postcreate-only /private/ubuntu/
        fi
        if test -f /oci-root/cold-repair-rustup; then
          /usr/bin/busybox cp -a /oci-root/cold-repair-rustup /private/ubuntu/
        fi
        if test -f /oci-root/cold-rustup-provider; then
          /usr/bin/busybox cp -a /oci-root/cold-rustup-provider /private/ubuntu/
        fi
      fi
    fi
    /usr/bin/busybox rm -rf /oci-root
    mkdir /oci-root
    mount --bind /private/ubuntu /oci-root
    echo SEMIO_LINUX_PRISTINE_DISK_BACKED_BASE
    ;;
esac
mount --bind /dev /oci-root/dev
mount --bind /proc /oci-root/proc
mount --bind /sys /oci-root/sys
suffix=
if test -n "$frozen"; then
  mkdir -p /oci-root/cold-view
  mount --bind /source /oci-root/cold-view
  chroot /oci-root /usr/local/bin/node /cold-source-verify.mjs /cold-view /cold-source.json "$frozen"
  /usr/bin/busybox umount /oci-root/cold-view
  suffix="-$(printf '%.16s' "$frozen")"
elif test -r /oci-root/cold-release-overlay; then
  release_overlay=$(/usr/bin/busybox cat /oci-root/cold-release-overlay)
  printf '%s\n' "$release_overlay" | grep -Eq '^[a-f0-9]{16}$'
  suffix="-release-$release_overlay"
fi
mkdir -p "/private/top$suffix" "/private/work$suffix" /private/home
mkdir -p /oci-root/workspaces/semio /oci-root/home/vscode
mount -t overlay overlay -o "lowerdir=/source,upperdir=/private/top$suffix,workdir=/private/work$suffix" /oci-root/workspaces/semio
mount --bind /private/home /oci-root/home/vscode
chown 1000:1000 /private/home
chroot /oci-root /bin/bash -ec '. /etc/os-release; test "$VERSION_ID" = 24.04; test -r /workspaces/semio/Cargo.toml; command -v cc; ! command -v go; ! command -v repo; df -h /workspaces/semio; cat /proc/meminfo | head -3'
echo SEMIO_LINUX_PRISTINE_MOUNTS_PASS

read -r bootline < /proc/cmdline
case " $bootline " in
  *" semio.cold=mount "*) ;;
  *)
    prepare_overlay_writes
    if test -z "$frozen"; then
      chroot /oci-root /usr/local/bin/node /cold-isolate.mjs /workspaces/semio "$(/usr/bin/busybox cat /oci-root/cold-host-checkout)"
    fi
    modprobe virtio_net
    for name in /sys/class/net/*; do
      interface=${name##*/}
      if test "$interface" != lo; then break; fi
    done
    /usr/bin/busybox ifconfig "$interface" up
    /usr/bin/busybox udhcpc -i "$interface" -s /cold-network -f -q -n -t 8
    case " $bootline " in
      *" semio.cold=docker "*)
        mkdir -p /oci-root/usr/lib/modules /oci-root/dev/pts /oci-root/run
        mount -t tmpfs -o mode=0755,nosuid,nodev tmpfs /oci-root/run
        mount -t cgroup2 none /oci-root/sys/fs/cgroup
        mount -t devpts -o mode=620,ptmxmode=0666 devpts /oci-root/dev/pts
        mount --bind /modules/modules /oci-root/usr/lib/modules
        mkdir -p /oci-root/cold-runtime
        /usr/bin/busybox cp /usr/bin/busybox /oci-root/cold-runtime/busybox
        loader="/lib/ld-musl-$(/usr/bin/busybox uname -m).so.1"
        /usr/bin/busybox cp -L "$loader" /oci-root/cold-runtime/ld-musl.so.1
        if ! test -f /init; then /usr/bin/busybox cp /cold-init /init; fi
        exec /usr/bin/busybox switch_root /oci-root /bin/bash /cold-docker guest-root
        ;;
    esac
    case " $bootline " in *" semio.cold=install "*) operation=install ;; *) operation=seed ;; esac
    chroot /oci-root /usr/sbin/runuser -u vscode -- /bin/bash -ec 'cd /workspaces/semio; exec /bin/bash /cold-seed "$@"' -- "$operation" "$resume" "$frozen" "$compiler_memory"
    if test -f /oci-root/cold-release; then
      mkdir -p /oci-root/cold-output
      mount -t virtiofs release-output /oci-root/cold-output
      chroot /oci-root /usr/local/bin/node /cold-release-observation.mjs /workspaces/semio /cold-output
      chroot /oci-root /usr/sbin/runuser -u vscode -- /bin/bash -ec 'cd /workspaces/semio; exec /bin/bash /cold-release-install.sh' > /oci-root/cold-output/installation.log
      sync
      echo SEMIO_LINUX_PRISTINE_RELEASE_PASS
    fi
    ;;
esac
