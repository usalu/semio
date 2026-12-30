cd /Users/ueli/Documents/semio
export SEMIO_LAND_REMOTE=never SEMIO_TEST_FILE_OFFLOAD=never
export SEMIO_REPO_SELF_REINSTALL=off NO_COLOR=1 SEMIO_REAL_LAUNCHD_TESTS=0 SEMIO_FLEET_STORE_ROOT="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/🗑️generated/graph-reads-store"
for s in graph-refresh-reached-red-stage graph-refresh-reached-stage; do
 repo stage test $HOME/.local/share/semio/$s --language=en -- '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🧪️tests/📌️per-target-plan/🟦️.ts' > "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/🗑️generated/graph-reads-plan-$s.log" 2>&1
 echo "exit $?" >> "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/🗑️generated/graph-reads-plan-$s.log"
done
