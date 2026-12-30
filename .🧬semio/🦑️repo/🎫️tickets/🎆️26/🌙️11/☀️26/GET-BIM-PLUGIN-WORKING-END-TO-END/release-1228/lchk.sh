#!/bin/zsh
# lchk.sh N : wasm check of the BIM component in ~/.sbct/live (live repo + merge); one cargo at a time, admitted
L=$HOME/.sbct/cargo.lock; until mkdir "$L" 2>/dev/null; do p=$(cat "$L/pid" 2>/dev/null); [ -n "$p" ] && ! kill -0 "$p" 2>/dev/null && rm -r "$HOME/.sbct/cargo.lock"; sleep 3; done; echo $$ > "$L/pid"; trap 'rm -r "$HOME/.sbct/cargo.lock"' EXIT
cat > ~/.sbct/lcmd.sh <<X
#!/bin/zsh
export HOME=$HOME CARGO_HOME=$HOME/.sbct/cargohome RUSTUP_HOME=$HOME/.rustup LANE=live
unset RUSTC_WORKSPACE_WRAPPER CARGO_BUILD_RUSTC CARGO_ENCODED_RUSTFLAGS RUSTFLAGS
. $HOME/.sbct/env.sh; export SRC=$HOME/.sbct/live; cd \$SRC
exec \$CARGO check -j ${J:-4} --keep-going --target wasm32-wasip2 --manifest-path "\$SRC/🌎️hub/🧩️compositions/🏙️bim/🧩️component/📦️packages/🦀️rust/Cargo.toml" -p semio-hub-bim-component
X
chmod +x ~/.sbct/lcmd.sh; cd /Users/ueli/Documents/semio
SEMIO_LANGUAGE=en repo capacity run --memory=${MEM:-1800} --cpu=4 -- ~/.sbct/lcmd.sh > ~/.sbct/lcheck$1.log 2>&1
echo "exit $?"; command grep -aE '^error' ~/.sbct/lcheck$1.log | sort | uniq -c | sort -rn | head -40 | cut -c1-220
