#!/bin/zsh
# run.sh <label> <config> <compiler...>
l=$1; c=$2; shift 2
nice -n 10 /usr/bin/time -l "$@" -p $c > $l.out 2> $l.time; e=$?
echo "$l exit=$e $(awk '/real/{print "wall="$1" user="$3}/maximum resident/{printf " rssMB=%d",$1/1048576}/peak memory footprint/{printf " footMB=%d",$1/1048576}' $l.time | tr '\n' ' ') errors=$(grep -c 'error TS' $l.out)"
