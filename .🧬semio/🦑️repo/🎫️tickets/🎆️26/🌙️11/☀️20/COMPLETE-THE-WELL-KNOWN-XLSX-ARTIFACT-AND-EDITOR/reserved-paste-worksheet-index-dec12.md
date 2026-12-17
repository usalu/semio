# Reserved Paste Worksheet Index

The isolated worksheet index candidate now accepts the reserved request directly. Each forward turn checks the original effect and charges one Work unit before qualifying the Store read. It refuses to open either the packet or the worksheet when source authority has changed. Local directory turns retain the packet without opening its projection. The close entry point uses the original packet, so cancellation can still release the index after a different workbook revision has become current.

While tracing the actual fixed-page close, the directory's last step was found to return `Complete` with a paid copy receipt. The earlier worksheet close code dropped that receipt and could continue into another child in the same turn. The candidate now returns every nonempty directory receipt immediately. Worksheet cleanup resumes on the next turn and can proceed with the remaining owners after receiving a zero-progress completion from the directory.

## Evidence

- `20261212T224310972Z-79679-1l3kox` compiled and executed the exact staged index entry points with modeled Store, packet, and directory types. All 11 cases passed. These include stale Store refusal, foreign and cancelled forward turns, directory-only advance, Work starvation, delayed packet availability, and cleanup after cancellation with a stale Store base. The modeled directory operation used all eight available Work units including the authority charge, with zero packet projections.
- `20261212T224434379Z-81607-re2nmh` matched all 11 native outcomes with the independent SQLite transition oracle. A second native fixture confirmed that the exact new directory condition preserves the final copied-metadata receipt in its own turn. Both staged source files passed Rust syntax validation.
- Exact staged SHA-256 digests are `44851337c7484cd5e8583874991d9bd6c442b7c609db3af878dc7c2baa35e65b` for the index entry points and `4d9dcaa8e6a9da95c0c62c7d07366c1e11a2d594cd18a14a383b21111cae1fbb` for worksheet presence. These are isolated ticket candidates. Framework typechecking and the mounted route remain unverified.

## Remaining integration

The reserved paste driver needs to call the staged forward and close entry points and retire the index before marking its packet as closing. The prepared Store mutation still needs its exact result and cancellation path. The current native and mounted compiler runs remain queued. The latest capacity sample had 1,016 MB of schedulable headroom, below the smallest pending XLSX check's 1,348 MB reservation.

The browser handler correlates terminal completion by app instance and operation and includes the admitted generation when requesting cancellation. The source-work tests passed nine cases. The command-funnel fixture stopped in collection because Vitest supplied a non-file URL for its JSON fixture. Its recovery runner is being checked independently. This evidence does not exercise paste and cancellation in the real browser.
