#!/usr/bin/sh
set -eu
if test "$1" = bound || test "$1" = renew; then
  /usr/bin/busybox ifconfig "$interface" "$ip" netmask "$subnet" up
  for gateway in $router; do
    /usr/bin/busybox route add default gw "$gateway" "$interface"
    break
  done
  for server in $dns; do printf 'nameserver %s\n' "$server"; done > /oci-root/etc/resolv.conf
fi
