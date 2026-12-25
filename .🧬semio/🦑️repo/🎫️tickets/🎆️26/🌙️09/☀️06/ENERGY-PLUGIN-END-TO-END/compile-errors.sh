#!/bin/sh
# usage: compile-errors.sh LOG — prints the real compile errors of a component build log; exit 1 when there is none. A unit the memory broker did not run
# (`admission-tempfail`) also ends in `could not compile`, which is therefore no error of its own.
sed 's/\x1b\[[0-9;]*m//g' "${1:?log}" | grep -aE '(^|: )error(\[E[0-9]+\])?: ' | grep -avE 'error: (could not compile|Native build failed|build failed)|native-build\]' | awk '!seen[$0]++' | cut -c1-280 | grep .
