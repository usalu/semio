#!/bin/zsh
# waits until train.log gains a new END line, then prints it and exits
L="${0:A:h:h:h}/🗑️generated/H403/train.log"
n=$(grep -c ' END ' "$L")
while [ $(grep -c ' END ' "$L") -le $n ]; do sleep 30; done
grep ' END ' "$L" | tail -n +$((n+1))
