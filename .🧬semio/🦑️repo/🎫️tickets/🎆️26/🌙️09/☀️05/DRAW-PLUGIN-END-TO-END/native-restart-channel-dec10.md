# Native Restart Channel

The repo reinstall run ended with exit 75 after seeing live Cargo.lock change. Its next-step handoff could not create `semio-stale-reexec-*.json` under the Rust lane's temporary directory. The log shows the missing directory and no replacement attempt after that write failure.

The neutral supervision fixture reproduces the failure with the actual worker and trampoline. The first worker removes its temporary lane before requesting a restart. The previous supervisor chose its response channel inside that lane, logged ENOENT, and ended at exit 75 instead of returning the eventual worker's exit 7.

Both restart supervisors now select the existing absolute run-record directory when the launcher provides one. The worker's temporary lane retains its existing lifetime. A process without an available run record uses the existing temporary-directory path. The channel still carries a nonce, validates the PID and request, and is removed after the supervised command.

The independent Python subprocess model reproduced the deleted-lane failure and the four-worker sequence with a durable channel. All 14 JavaScript supervisor, format-stamp, and restart-resilience tests passed with 148 assertions. The regression used the real JS process supervisor. The active native installer requires a subsequent matching promotion before this repair can be credited with recovering that invocation.
