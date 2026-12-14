# Layout progress at 18:47 CET

This continuation changed the production Original lookup, the authenticated socket handoff, and native storage diagnosis. The prior continuation changed broker reservation settlement and WAL admission, so progress spans both turns. The full Layout goal remains active.

## Authenticated Original lookup

The mounted authenticated Original-media query uses the Layout replay cursor to compare link identity. It formerly ran one cursor advance and one set of retained-grant, yield, and cancellation checks per matching ID byte. The cursor now compares bounded chunks of up to 64 bytes, limited by the caller's remaining fuel. The caller funds the full compared slice before moving the cursor and rechecks its limits before each chunk. Exact byte equality, Unicode byte boundaries, duplicate detection over the whole scan, the 4,096-link limit, and the separate 160-work materialization quote for available content are preserved.

The installed Python SQLite oracle confirmed exact byte results for seven neutral cases. An independent Node comparison matched all 35 case-and-fuel combinations. The authored cases took 1,400 cursor visits at one byte and 38 visits at 64 bytes in the Node comparison. This is operation-count evidence from the fixtures. Rustfmt parsed the real source, and the scoped Git whitespace check passed. The managed standalone Rust compile failed before compilation because the live platform exports and stored dependency image are unavailable. The actual Rust owner test, authenticated Original query, and user-visible timings remain pending.

## Drawing fanout

The authenticated document socket now shares the existing immutable CommandBatch vector through actor submission. Successful fanout receives the same vector when unique and copies if another owner still holds a share. It no longer eagerly copies the complete row payload before knowing the outcome. The engine and native log actor fixtures cover the shared fallback and pointer-identical transfer after successful settlement. Rustfmt parsed the files. Both compiled tests and the small Rust custody proof remain unrun. Drawing still needs the durable parent-and-genesis owner. [Shared batch custody](SHARED-BATCH-CUSTODY-20261213.md)

## Build recovery

The native read-only doctor probe now recognizes dangling repository-owned node_modules links into the declared dependency mount even if the partition directory is absent. Its guard distinguishes those links from unrelated symlinks and optional storage. The independent Node checks and Rust syntax parsing passed. The installed binary still needs rebuilding. [Cache startup investigation](cache-startup-investigation.md)

At the 18:39 CET sample, g1-m17 had 16,564,322,304 free bytes against the dependency image's 29,177,675,776-byte first-open admission floor. The native cache status still reported dependencies absent, and the daemon lock still identified PID 6061. The source loader failure and the missing stored dependency prevented full native compilation. A real Native window, a fresh signed Browser journey, and authenticated Drawing parent-and-genesis replay are pending. The source checks do not establish cold or warm product latency. This turn performed no forced replica rejoin, restart, publication, or cache reclamation.
