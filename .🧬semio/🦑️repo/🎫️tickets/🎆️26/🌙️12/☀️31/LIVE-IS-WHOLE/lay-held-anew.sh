#!/bin/sh
# 🔁️ Lays the held source folders anew over live, each with a lock that fits, one after the other. Usage, from the checkout root: sh lay-held-anew.sh
D="$(dirname "$0")"; l(){ python3 -I "$D/lay-with-lock.py" "$@"; }
l acoustic-whole-union-CHECK-ONLY-stage whole-15 "$D/whole-15.tsv" acoustic --tests
l norm-deferred-work-has-its-framework-half-stage whole-16 "$D/whole-16.tsv" norm --tests
l norm-deferred-work-has-its-framework-half-stage whole-16 "$D/whole-16.tsv" din4108 --tests
l fem-calls-the-new-engine-stage whole-14 "$D/whole-14.tsv" fem3d
l fem-calls-the-new-engine-stage whole-14 "$D/whole-14.tsv" fem2d
l renderer-mends-2-stage,suppressed-owners-cautious-proposal-stage whole-17 "$D/whole-17.tsv" renderer
