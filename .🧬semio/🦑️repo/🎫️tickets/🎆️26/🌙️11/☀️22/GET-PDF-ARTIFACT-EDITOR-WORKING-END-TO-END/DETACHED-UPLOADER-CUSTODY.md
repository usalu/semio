# Detached Uploader Custody

Read-only inspection of the observed uploader root found 2,570 queued JSON jobs. The worker must therefore retain its durable queue during a transport outage; the empty-spool idle defect alone does not explain that worker. The existing worker was not signalled or modified.

The detached uploader previously used the cache root as its working directory, which holds the mounted Rust image busy even while no job is running. It now resolves the cache root before passing it explicitly as --root and starts in the filesystem root. The command handler resolves that explicit root and the drainer reads queue and cache paths through it; the job keeps its own explicit paths. The implementation does not add a lease or change the queue.

When the transport is down, an empty spool now exits after its idle window and follows the existing release/recheck protocol; a nonempty spool continues waiting without rewriting jobs. The focused run passed 3 tests and 16 assertions, including SQLite-checked neutral idle vectors and the real drain loop with a fake clock and no volume. The existing broader outage test was attempted with ticket-local scratch but the CAS low-space guard refused its fixture write before the assertions (188 MiB reported free). No live retry, heavy build, or volume change was performed.
