#!/bin/zsh
# 🧊️ Runs every brep kernel crate's tests (opt-level 2, shared kernel2 target) under one capacity grant; per-crate results in kernel-suites-fix.txt.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; G=$T/🗑️generated
export PATH="/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$PATH"
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$G/kernel2-target CARGO_BUILD_BUILD_DIR=$G/kernel2-build
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off CARGO_PROFILE_DEV_OPT_LEVEL=2
cd /Users/ueli/Documents/semio/🧰️framework || exit 1
fail=0; : > $G/kernel-suites-fix.txt
for p in ${=KP:-semio-framework-3d-brep-construction-unit-tests semio-framework-3d-brep-solid-topology semio-framework-3d-brep-engine-tests semio-framework-3d-brep-tessellation} ; do for a in 1 2 3; do cargo test -j 2 --no-fail-fast -p $p > $G/ksf-$p.txt 2>&1; rc=$?; grep -q "signal: 15, SIGTERM\|signal: 9" $G/ksf-$p.txt || break; sleep 30; done
  echo "$p exit $rc $(grep -h '^test result' $G/ksf-$p.txt | tr '\n' ' ' | cut -c1-200)" >> $G/kernel-suites-fix.txt; [ $rc -ne 0 ] && fail=1; done
echo "all fail=$fail" >> $G/kernel-suites-fix.txt; exit $fail
