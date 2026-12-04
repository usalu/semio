# Public Snapshot Executable Mode

The outer command snapshot now records the executable classification of each physical regular file. It uses any POSIX execute bit and a false classification on Windows. The native inventory reads the classification with the existing metadata. On macOS, the same APFS bulk record supplies the access mask. Native delta checks and TypeScript listing checks compare the same fingerprint. Copy retries refuse a source that changes classification during the copy, and a materialized lane with the wrong classification is refreshed.

The sealed digest includes an executable marker for executable files. Raw SHA-256 values stay available for Cargo source receipts and lockfile projections. Links keep their normalized target identity. Whole-closure verdicts compared with the admitted fingerprint and recorded-file verdicts hashed through the stable file descriptor now detect mode-only edits. Own-write comparison uses the same class. The native inventory and digest workers require the new request version, so an earlier executable declines the request and the caller uses its local reader.

The journal retains the executable classification already declared by replica put events. When bytes have arrived but the current permission differs, the event stays pending. The next acquisition can apply the change and refresh the same physical lane after the permission arrives, without a second event.

## Physical listing and journal

The red proof used actual TypeScript and Rust inventory lanes. It changed only `run.sh`'s other execute bit while preserving inode, extent and modification time. Both paths initially reused the nonexecutable copy and unchanged digest for listing and journal acquisition. Both recorded-file and whole-closure verdicts initially returned valid.

With the change, each real listing recopied the one file. Each journal lane advanced to a new generation and exposed the executable copy under its existing path. Both readers produced a changed digest and both verdicts returned void. The native run exercised the inventory, delta and digest subprocesses and the admitted native descriptor worker for recorded-file reads. Both red and green results were reproduced with Bun and the physical import closures. The maintained journal fixture also exercised a mode event arriving before the local chmod and the reverse transition back to the original digest. [Process proof](verify-public-snapshot-modes.mjs) · [Physical runner](verify-public-snapshot-modes.py)

## Verification

Nine maintained Bun tests passed from a short physical checkout closure with 83 assertions. The native inventory, delta and digest agreed with the independent Python stat and digest oracles. The macOS CLI rebuilt successfully. The inventory package cross-checked for x86_64 Windows gnullvm and x86_64 Linux GNU. Runtime coverage was on macOS.

A broader Bun run passed the warm-lane and incremental journal checks before timing out in the separate full snapshot suite. The first attempt's physical closure omitted the Python inventory helper, which the passing focused rerun included. The broader run also reported a macOS temporary-path spelling mismatch between `/var` and `/private/var` in the graph-planning fixture.
