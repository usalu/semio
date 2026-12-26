set -eu -o pipefail
cd "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/production"
export GUEST_MODE=release SEMIO_NATIVE_TRANSPILE_BIN=/Users/ueli/.sbc/tools/semio-native-transpile SITE_TREE=/Users/ueli/.sbcp/w SITE_STAGE=/Users/ueli/.sbcp/site SITE_SESSION=/Users/ueli/.sbcp/session
./publish-site.sh bundle
./publish-site.sh assemble
python3 -I ./check-site.py $SITE_STAGE
echo BUILDDONE
