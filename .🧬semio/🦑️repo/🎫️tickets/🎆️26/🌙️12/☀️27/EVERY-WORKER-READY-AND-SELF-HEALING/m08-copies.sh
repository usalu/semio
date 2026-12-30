#!/bin/zsh
# One copy of m08's unsent work when its disk falls below 2.5 GiB and one more below 1.1 GiB (main session, 14:25). Reads the free space from the store.
cd "${0:A:h}"; export SEMIO_REPO_SELF_REINSTALL=off
for limit in 9 1.1; do
  until python3 -I -c "import json,sys;sys.exit(0 if json.load(open('/Users/Shared/semio-store/v1/origins/g1-m08/host.json'))['disk']['freeBytes']/2**30<$limit else 1)"; do sleep 20; done
  echo "$(date +%T) below $limit GiB: copy"; timeout 900 python3 -I hour-save.py m08 13:30; echo "$(date +%T) copy exit $?"
done
