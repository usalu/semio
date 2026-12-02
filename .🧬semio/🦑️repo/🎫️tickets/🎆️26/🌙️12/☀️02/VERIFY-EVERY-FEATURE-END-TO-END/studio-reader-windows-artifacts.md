# Studio Reader Windows Artifacts

The existing Windows watcher smoke exercised the actual supervisor and native watcher with a test reader, not the OS runner. The broad ticket's `studio-native-watch-exclusions.md` and `studio-watch-contract-recheck.md` report no `semio-os-run.exe` in the repository cache or `C:/semio/target`. A bounded search of the named J: WGPU, WFC harness and Print lanes also found no such executable; the J: target directory names contain no Studio or OS-run lane. This does not inventory every external disk location.

The authoritative user entry is `repo os run <bundle>.studio --watch`. `🎛️commands/🧩️os/🟦️.ts` supplies the authored host-driver policy, builds `semio-os-run`, provisions the resident native watcher and supervises both. `👁️watch/🏗️build/🟦️.ts` invokes the Cargo relay with `build -p semio-os-run --bin semio-os-run --message-format=json` and accepts exactly one bin compiler-artifact executable. A real workflow needs a valid Studio bundle and its workflow and artifact inputs, the host policy, the runner and the issued native watcher; no warm complete runner or validated small build route was established. The Rust watch decoder unit fixtures exercise framed input but do not constitute a real runner session.

No build, execution or product edit was performed during this audit.
