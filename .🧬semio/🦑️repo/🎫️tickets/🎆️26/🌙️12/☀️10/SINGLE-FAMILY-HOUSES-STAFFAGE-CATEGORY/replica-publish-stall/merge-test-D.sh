cd /Users/ueli/Documents/semio
M="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree"
repo capacity run --memory=2048 --language=en -- repo test-file "$M/🛡️resilience/🧪️tests/🟦️.ts" "$M/🛡️resilience/🧪️tests/💓️beat.ts" "$M/🛡️resilience/🧪️tests/📌️event-pins.ts" "$M/🩺️attest/🧪️tests/🟦️.ts" "$M/🩺️attest/🧪️tests/🧩️incomplete-check.ts" > /private/tmp/claude-501/s/608184944292/scratchpad/mg/testD-ts.txt 2>&1
echo "ts exit $?" >> /private/tmp/claude-501/s/608184944292/scratchpad/mg/testD-ts.txt
repo capacity run --memory=2048 --language=en -- repo cargo --store=shared --configuration=prototype --parallelism=2 -- test -p semio-framework-attest > /private/tmp/claude-501/s/608184944292/scratchpad/mg/testD-rs.txt 2>&1
echo "rs exit $?" >> /private/tmp/claude-501/s/608184944292/scratchpad/mg/testD-rs.txt
