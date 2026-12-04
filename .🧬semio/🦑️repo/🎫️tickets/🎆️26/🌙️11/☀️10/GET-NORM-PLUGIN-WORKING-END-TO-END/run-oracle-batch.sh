#!/bin/sh
D=$(dirname "$0")
for pair in "$@"; do
  s=${pair%%:*}; c=${pair##*:}
  n="or-$(echo $c | tr -cd 'a-z0-9')"
  "$D/run-norm-case.sh" exhaustive oracle "$s" "$c" "$n"
done
