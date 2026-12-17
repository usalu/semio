#!/bin/sh
case "$3" in
  semio_hub_*_component) exec python3 "$(dirname "$0")/component-link.py" "$@" -Zno-parallel-backend -C link-arg=--threads=1 ;;
  *) exec "$@" ;;
esac
