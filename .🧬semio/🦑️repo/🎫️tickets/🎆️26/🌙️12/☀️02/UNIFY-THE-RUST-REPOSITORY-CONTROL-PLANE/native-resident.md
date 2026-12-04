# Resident client

The Rust public entry can forward a plain build invocation to a resident on a private Unix-domain socket. Worktree identity, bounded target selection, agent identity, token lifetime and scope follow the service protocol. The shared stream decoder writes raw output, forwards interruption, and preserves the service's exit status. Once output or acceptance establishes that the command started, a lost connection returns status 70. This prevents a second execution under automatic fallback.

The [socket check](verify-resident.py) starts a separate public CLI process and validates the transmitted capability independently with Python HMAC and SHA-256. It checks binary stdout, Ctrl+C, and connection loss after acceptance. Each case verifies one completed run record with its exit code and recorded stdout. The process tests ran on macOS against a ticket-local checkout. Rust also matches the service's shared endpoint, capability, eligibility and mode vectors. The Go route suite and Rust CLI suite check leading language, workers and graph-policy options.

The schema now bounds request acceptance at five seconds and cancellation acknowledgement at one second. Rust, Go and Bun passed the socket fixture for silent peers before acceptance and interrupted peers before or after acceptance. The resident service suite passed 37 tests with 763 assertions.
