#!/bin/sh
# Builds the repo binary and retries while a peer's in-flight edit breaks an unrelated crate.
cd /Users/ueli/Documents/semio || exit 2
G="$(cat /private/tmp/claude-501/s/488466868768/scratchpad/gpath)"
for attempt in 1 2 3 4 5 6 7 8; do
  env CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= nice -n 10 cargo build -j2 -p semio-framework-repo-cli --bin repo > "$G/cargo-integ-build.log" 2>&1 && { echo green $attempt; exit 0; }
  grep -q "semio-framework-repo-cli\|repo-cargo-native\|cargo-grant\|🛤️session" "$G/cargo-integ-build.log" && grep -E "^error" "$G/cargo-integ-build.log" | grep -q "could not compile .semio-framework-repo-cli\|could not compile .semio-framework-repo-cargo-native" && { echo mine $attempt; exit 1; }
  sleep 45
done
echo gave-up; exit 3
