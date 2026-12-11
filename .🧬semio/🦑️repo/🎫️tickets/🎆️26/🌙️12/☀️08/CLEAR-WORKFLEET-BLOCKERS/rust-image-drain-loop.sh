#!/bin/sh
cd "$(dirname "$0")/../../../../../../.." || exit 1
while :; do
 repo cache gc --image-drain 2>&1 | grep '^\[repo cache\] image' >> "$(dirname "$0")/🗑️generated/drain.log"
 sleep 30
done
