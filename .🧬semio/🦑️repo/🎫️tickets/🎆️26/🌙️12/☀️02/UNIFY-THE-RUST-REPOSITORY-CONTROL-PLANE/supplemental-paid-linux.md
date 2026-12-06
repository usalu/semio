# Linux supplemental capacity qualification

A disconnected ARM64 guest running Linux 6.18.60-0-virt aarch64 passed the physical booking test in 0.681 seconds, including VM launch and shutdown. The 768 MiB guest used one virtual CPU and only the loopback interface. The enclosing Repo gate reserved 1,536 MiB and one CPU. The native Linux test executable has SHA-256 `9541a58b2bd8dc7fb4924675c9216e843b9cd968878e0311e6b50c4234ea62ca`.

The test created a reservation with a floor, read the actual committed amount from the ledger, matched it to the issued receipt and session, and checked retirement. The macOS broker-disconnect and full compiler cancellation checks exercise separate process boundaries. [Linux receipt](🗑️generated/routes/supplemental-paid-linux.json) · [Guest serial](🗑️generated/routes/supplemental-paid-linux-serial.log) · [Guest driver](run-linux-owned-child-guest.py)

The first raw-Python command waited on the managed Rust image. Routing the guest driver through the registered Repo Python tool obtained a real compute reservation. Its cold build exceeded the driver's fixed two-minute limit while Cargo was still compiling dependencies. Removing the build-only deadline let the build finish under the enclosing grant. The virtualizer retains its own 90-second deadline.
