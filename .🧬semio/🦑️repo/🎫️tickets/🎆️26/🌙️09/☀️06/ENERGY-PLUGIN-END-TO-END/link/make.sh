W=/Users/ueli/.frz/energy-link
S=/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/aarch64-apple-darwin/bin
cd $W
[ -s linker-new.txt ] || python3 -I link2.py; head -c 1500 stderr.log | grep -a 'error' | head -5
python3 -I ld-core2.py || { head -c 2000 ld-core2.err; exit 1; }
./dfe/dfe core2.wasm core2-dfe.wasm keep.txt 2>&1 | grep -v refined
python3 -I sections.py core2-dfe.wasm core2-ready.wasm
mkdir -p /Users/ueli/.frz/energy-component-raw2
CORE=$W/core2-ready.wasm $S/wasm-component-ld -flavor wasm --wasm-ld-path=$W/ld-copy -o /Users/ueli/.frz/energy-component-raw2/semio_hub_energy_component.wasm
echo "component exit $?"; ls -la /Users/ueli/.frz/energy-component-raw2
