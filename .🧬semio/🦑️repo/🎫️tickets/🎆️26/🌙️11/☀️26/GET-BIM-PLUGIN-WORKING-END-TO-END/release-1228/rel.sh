#!/bin/zsh
# rel.sh N : optimised component build of ~/.sbct/$TREE under the machine's capacity admission
L=$HOME/.sbct/cargo.lock; until mkdir "$L" 2>/dev/null; do p=$(cat "$L/pid" 2>/dev/null); [ -n "$p" ] && ! kill -0 "$p" 2>/dev/null && rm -r "$HOME/.sbct/cargo.lock"; sleep 3; done; echo $$ > "$L/pid"; trap 'rm -r "$HOME/.sbct/cargo.lock"' EXIT
cat > ~/.sbct/relcmd.sh <<X
#!/bin/zsh
export HOME=$HOME CARGO_HOME=$HOME/.sbct/cargohome RUSTUP_HOME=$HOME/.rustup LANE=rel
unset RUSTC_WORKSPACE_WRAPPER CARGO_BUILD_RUSTC CARGO_ENCODED_RUSTFLAGS RUSTFLAGS
. $HOME/.sbct/env.sh; export SRC=$HOME/.sbct/${TREE:-ccy}; cd \$SRC
export CARGO_PROFILE_RELEASE_OPT_LEVEL=${OPT:-2} CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_PROFILE_RELEASE_STRIP=debuginfo CARGO_PROFILE_RELEASE_PANIC=abort CARGO_PROFILE_RELEASE_INCREMENTAL=false
exec \$CARGO build --release -j ${J:-5} --target wasm32-wasip2 --manifest-path "\$SRC/🌎️hub/🧩️compositions/🏙️bim/🧩️component/📦️packages/🦀️rust/Cargo.toml" -p semio-hub-bim-component
X
chmod +x ~/.sbct/relcmd.sh; cd /Users/ueli/Documents/semio
SEMIO_LANGUAGE=en repo capacity run --memory=${MEM:-4500} --cpu=6 -- ~/.sbct/relcmd.sh > ~/.sbct/rel$1.log 2>&1
echo "exit $?" >> ~/.sbct/rel$1.log
