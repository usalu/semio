# Process Identity Facade Recovery

Installer 60235 found that the process identity crate did not expose its existing socket-peer and owned-descendant owners. Restored the exact g1-m03 facade declarations: the socket peer module is public, and the descendant tree owner is publicly reexported on macOS only, matching the broker call and implementation cfg.

Both lower implementations and both Rust test modules matched g1-m03 byte for byte by SHA-256. The socket owner samples the kernel peer twice and verifies positive PID, birth and boot; the descendant owner retains process birth and verifies roster and ownership. No lower implementation or authority was changed. No Cargo or installer was run; native compilation and the existing Rust fixture tests remain to be verified by the managed run.
