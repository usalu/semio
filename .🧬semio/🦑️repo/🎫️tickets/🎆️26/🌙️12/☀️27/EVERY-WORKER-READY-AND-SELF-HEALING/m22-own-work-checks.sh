#!/bin/bash
# Holds the queue place of m22: the two short checks go first (main session, 19:06); the tests of m22 are in m22-own-work-tests.sh and queue after them.
D="$(cd "$(dirname "$0")" && pwd)"
sh "$D/mesh-partitions-again.sh"; a=$?
sh "$D/reclaim-request-type-checks.sh"; b=$?
echo "short checks: partitions $a, reclaim type $b"; [ $a -eq 0 ] && [ $b -eq 0 ]
