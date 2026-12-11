#!/bin/sh
# 🛡 deletes this ticket's private cargo target when the host disk drops below 6 GiB free
while :; do
  free=$(df -k / | awk 'NR==2{print int($4/1048576)}')
  [ "$free" -lt 6 ] && [ -d 🗑️generated/target ] && { rm -rf 🗑️generated/target; echo "$(date) freed target at ${free}GiB"; }
  sleep 60
done
