# Open file limit (RLIMIT_NOFILE) of fleet processes

Problem: launchd jobs start with soft 256 (`launchctl limit maxfiles`), so tests and builds hit EMFILE. The provisioning LaunchDaemon needs root.

Fix (no root): every long-lived entry raises its own soft limit to `max(soft, min(hard, kern.maxfilesperproc, targetSoft))`, children inherit it.

- Policy: `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🔓️open-files/🔣️policy.json` (`targetSoft` 65536).
- Rust: `⌨️cli/🔓️open-files/🦀️.rs` (extern getrlimit/setrlimit/sysctlbyname, no new crate), called first in `repo` (`🚪️entrypoint`) and `repo-dispatch` (`🚦️dispatcher`) main. The replica daemon and sidecars run under the `repo` launcher, so they inherit it.
- Vectors: `🔓️open-files/🧪️vectors.json`; Python oracle `🧪️oracle.py`; Rust test reads the same vectors.
- Shell: `🔩️native/🥾️bootstrap/🐚️.sh` raises `ulimit -n` best-effort; `🔁️replica/🥾️entry/🐚️.sh` already did.
- Windows: no per-process handle limit of this kind, nothing needed.
- Verification: oracle ok (6 vectors); module tests pass standalone (2 passed). Workspace `cargo check -p semio-framework-repo-cli` currently fails in unrelated dependencies under concurrent edits (value-native-decoding-retirement, repo-cache-status, fleet-status-reader-context, graph-generation-reader).
