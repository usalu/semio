#!/usr/bin/env bash
export CARGO_TARGET_DIR='C:\t\hx' CARGO_BUILD_BUILD_DIR='C:\t\hx' TMP='C:\t\hxtmp' TEMP='C:\t\hxtmp' TMPDIR='C:\t\hxtmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 RUSTC_WRAPPER= RUST_MIN_STACK=134217728
run() { tag=$1; dir=$2; pkg=$3; shift 3; for attempt in 1 2 3 4 5 6 7 8 9 10 11 12; do (cd "$dir" && cargo test -j 3 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' -p "$pkg" "$@" > /c/t/hx-$tag.log 2>&1; echo "rc=$?" >> /c/t/hx-$tag.log); if grep -aq "could not compile" /c/t/hx-$tag.log; then echo "attempt $attempt $(date +%H:%M)" >> /c/t/hx-$tag.attempts; sleep 150; else break; fi; done; }
P3="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d"; P2="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d"
run t-vj "$P3" semio-s-artifact-fem-3d-editor-visual-job --lib -- --test-threads=1 --skip house
run t-s2 "$P2" semio-s-artifact-fem-2d-editor-session --lib -- --test-threads=1 replacement_request mounted_demo_static
run t-house "$P3" semio-s-artifact-fem-3d-editor-visual-job --lib -- --test-threads=1 --nocapture house
echo done > /c/t/hx-run5.done
