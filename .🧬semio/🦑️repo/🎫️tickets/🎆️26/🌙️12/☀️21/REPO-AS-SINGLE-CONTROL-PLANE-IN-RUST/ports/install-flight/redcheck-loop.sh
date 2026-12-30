for where in without with; do
  [ $where = with ] && patch -p1 -i ck.patch >/dev/null
  for i in 1 2 3 4 5 6; do echo "$where $("/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun" test --timeout 60000 -t "a cancelled capture rejects" "./🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/🟦️.ts" 2>&1 | grep -aE " (pass|fail)$|Received" | tr '\n' ' ')"; done
done
patch -p1 -R -i ck.patch >/dev/null
cd /Users/ueli/Documents/semio
for i in 1 2 3 4 5 6; do echo "live $("/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun" test --timeout 60000 -t "a cancelled capture rejects" "./🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/🟦️.ts" 2>&1 | grep -aE " (pass|fail)$|Received" | tr '\n' ' ')"; done
