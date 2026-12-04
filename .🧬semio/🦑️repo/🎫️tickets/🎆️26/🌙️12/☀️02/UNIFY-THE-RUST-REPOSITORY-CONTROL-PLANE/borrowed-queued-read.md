# Borrowing a queued read

The Rust queue issues a read grant once the registered request passes fairness and obtains the actual SQLite reader. Each grant borrows the queue registration. It checks the directory, resource key and current database device and inode before confirming coverage. A renamed database and newly created database with the same resource row failed both the existing grant check and repeat issuance on macOS. The example worker now uses this interface.

All seven transaction tests passed, including the four binding cases and a real macOS replacement. Independent SQLite exclusive writers obtained three locks in foreign namespaces and were blocked only on the original. A separate client compiled with a borrowed grant. A second client that closed the registration before using its grant failed with the expected Rust borrow error E0505. This change followed the a2d286d6 release snapshot and is in source. Writing a consumer still requires independently establishing the correct image, mapping and journal identities.

Inputs and standalone verifiers are check-borrowed-lease.rs, check-borrowed-lease-lifetime.rs, verify-queued-read-api.py and verify-queued-read-binding.py in this ticket. The portable input is transaction/🧪️tests/binding.json.

## Ticket and claim publication

A separate deterministic regression replaced the newly created pathname while its original descriptor remained open. The old implementation accepted the replacement. Publication now compares the original descriptor identity and link count with the named entry before recording ownership. Both portable cases matched independent Node filesystem observations. All eight Rust transaction tests and 55 filesystem workspace tests passed. Running the latter suite also exposed and fixed two old test initializers missing the physical link count.
