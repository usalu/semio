#!/bin/zsh
out="$1"; seconds="${2:-1200}"; end=$((SECONDS+seconds))
cd /Users/ueli/Documents/semio
while [ $SECONDS -lt $end ]; do
  t=$(date -u +%FT%TZ)
  h=$(curl -s -m 5 -o /dev/null -w "%{http_code} %{time_total}" http://192.168.178.70:6094/healthz)
  n=$(env -u SEMIO_SEALED_PARTITION_PIN -u SEMIO_SEALED_PARTITION_DIGEST -u SEMIO_SEALED_PARTITION_ROOT -u SEMIO_SEALED_WORKSPACE_ROOT timeout 60 repo remote-execution status --language=en 2>/dev/null | python3 -c "
import sys,json
try:
 d=json.load(sys.stdin);w=d['server']['workers'];print(len(w),' '.join(sorted(x['name'].split('.')[0].split('-')[-2] if False else x['host'].split('.')[0] for x in w)))
except Exception as e: print('err',e)")
  echo "$t cache=$h roster=$n" >> "$out"
  sleep 20
done
