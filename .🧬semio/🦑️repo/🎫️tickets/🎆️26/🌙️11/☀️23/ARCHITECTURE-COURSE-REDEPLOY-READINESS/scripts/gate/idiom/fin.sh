#!/bin/sh
cd "$(dirname "$0")"; : > fin.txt
for a in "?show=everything 375x812 light" "?show=peak 768x1024 dark" " 1440x900 dark"; do set -- $a; if [ $# = 2 ]; then ./one.sh "" $1 $2; else ./one.sh "$1" $2 $3; fi >> fin.txt; done
echo DONE >> fin.txt
