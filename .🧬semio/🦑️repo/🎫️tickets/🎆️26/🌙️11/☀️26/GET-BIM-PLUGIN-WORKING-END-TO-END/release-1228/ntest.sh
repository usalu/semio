#!/bin/zsh
# ntest.sh N cargo-test-args... : native BIM tests of ~/.sbct/next, one cargo at a time, admitted by the machine's capacity gate
L=$HOME/.sbct/cargo.lock; until mkdir "$L" 2>/dev/null; do p=$(cat "$L/pid" 2>/dev/null); [ -n "$p" ] && ! kill -0 "$p" 2>/dev/null && rm -r "$HOME/.sbct/cargo.lock"; sleep 3; done; echo $$ > "$L/pid"; trap 'rm -r "$HOME/.sbct/cargo.lock"' EXIT
N=$1; shift
{ cat <<X
#!/bin/zsh
export HOME=$HOME CARGO_HOME=$HOME/.sbct/cargohome RUSTUP_HOME=$HOME/.rustup LANE=nexttest BIM_BLESS=$BIM_BLESS
[ -n "\$BIM_BLESS" ] || unset BIM_BLESS
unset RUSTC_WORKSPACE_WRAPPER CARGO_BUILD_RUSTC CARGO_ENCODED_RUSTFLAGS RUSTFLAGS
. $HOME/.sbct/env.sh; cd $HOME/.sbct/next
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_DEV_CODEGEN_UNITS=16
X
echo "exec \$CARGO test -j ${J:-4} --no-fail-fast --manifest-path \"$HOME/.sbct/next/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml\" ${(q)@}"; } > ~/.sbct/ntestcmd.sh
chmod +x ~/.sbct/ntestcmd.sh; cd /Users/ueli/Documents/semio
SEMIO_LANGUAGE=en repo capacity run --memory=${MEM:-4500} --cpu=5 -- ~/.sbct/ntestcmd.sh > ~/.sbct/ntest$N.log 2>&1
echo "exit $?" | tee -a ~/.sbct/ntest$N.log; command grep -aE '^error|^test result|FAILED|panicked' ~/.sbct/ntest$N.log | sort | uniq -c | sort -rn | head -50 | cut -c1-240
