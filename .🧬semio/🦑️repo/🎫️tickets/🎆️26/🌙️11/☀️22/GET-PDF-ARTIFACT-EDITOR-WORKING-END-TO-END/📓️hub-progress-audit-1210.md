# Active Hub progress audit

The held `b0164726da11` Cargo jobserver exposes resizing to its in-process owner, but its typed contract-mismatch branch exits its growth loop. No supported live reactivation was found. The running process was not changed; its independently coordinated unit admission remains active.

The `cargo:artifact-plan` at log line 37358 reported 2,230 graph units. A streaming read after that line counted 1,926 compiler-artifact events, including 71 custom-build events, all marked non-fresh, and 1,726 approximate distinct package/target/kind/features identities. Events and graph nodes are not established as one-to-one, and identities can omit graph distinctions. Therefore subtracting the event count from the graph size does not reliably measure remaining units or elapsed time. Aggregates and the final link may dominate the remaining work. Recent log lines show live broker activity; they do not prove completion.
