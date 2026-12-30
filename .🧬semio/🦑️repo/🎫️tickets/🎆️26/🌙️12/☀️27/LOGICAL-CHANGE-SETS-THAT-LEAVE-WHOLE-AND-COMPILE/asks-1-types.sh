cd /Users/ueli/Documents/semio
nice -n 10 repo --language=en stage test /Users/ueli/.local/share/semio/m03-asks-1-stage -- "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🛌️idle/🧪️tests/🗜️images.test.ts" "🏢️semio-tech/📕️norms/🚪️release-command/🧪️tests/🟦️.test.ts" "🏢️semio-tech/📕️norms/🚪️release-command/🧪️tests/🔐️original.test.ts"; echo "TEST EXIT $?"
sh "${0%/*}/warden-half-tests.sh"
nice -n 10 repo --language=en stage test $HOME/.local/share/semio/half-sets-stage -- "🧰️framework/🛍️products/🦑️repo/🔨️modules/🧩️half-sets/🧪️tests/🟦️.test.ts"; echo "HALF SETS EXIT $?"
