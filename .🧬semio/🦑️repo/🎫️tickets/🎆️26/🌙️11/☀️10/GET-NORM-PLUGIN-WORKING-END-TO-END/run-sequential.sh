#!/bin/sh
# one repo job at a time: oracle cases first, then the Rust mutate cases, then the EN 1999 test-file runs
D=$(dirname "$0")
"$D/run-oracle-all2.sh"
"$D/run-rust-queue3.sh" "exhaustive|🧱️din4108|🧱️mutate-din4108-1|rs-din4108-mutate" "exhaustive|🌬️din16798|🌬️mutate-din16798-1|rs-din16798-mutate" "exhaustive|⚡️din18599|⚡️mutate-din18599-1|rs-din18599-mutate" "exhaustive|📇️iso16757|📇️mutate-iso16757-1|rs-iso16757-mutate" "exhaustive|🏭️vdi3805|🏭️mutate-vdi3805-1|rs-vdi3805-mutate"
"$D/run-testfile-queue.sh"
