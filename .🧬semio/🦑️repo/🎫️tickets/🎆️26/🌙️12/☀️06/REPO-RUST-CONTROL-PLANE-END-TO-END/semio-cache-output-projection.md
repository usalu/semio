# Semio Cache Output Projection

Capture and restore used a pairwise ancestor search for each output entry. A restore repeated the search to check whether the workspace already matched, and a pre-cancelled operation with no declared outputs could finish successfully. Capture and restore now share an ordered ancestor projection with a lookup set and bounded cancellation checkpoints. A restore reuses its selected roots when checking the current tree. Archive bytes and output order remain stable.

The regression was red in `20261216T120301489Z-10405-pjn3f8`. Six focused tests passed `20261216T120348844Z-11621-ln6i0g` including capture and restore, local and remote behavior, neutral root projection against SQLite and cancellation before and during selection. The frozen algorithm and the live projection selected the same 2,000 roots from 16,000 input paths in every pair `20261216T120451066Z-12957-wks8ka`. Median projection time across five timed pairs went from 9,892.96 ms to 3.88 ms, following one untimed warm-up pair. The comparison covers ancestor selection alone and excludes disk reads and restore writes.

The scheduler also requires a cache entry to name the selected task and describe roots admitted by its declared output paths. The check admits both literal output trees and authored glob roots, requires a complete directory chain inside a recorded tree, and runs before remote blobs are accepted or an output is restored. A local candidate that fails validation does not satisfy the single-flight waiter and is replaced under its ordinary key ownership by a successful execution. Three fixture cases reproduced inappropriate restores from benign inconsistent local and remote entries in `20261216T120528255Z-13756-fypo2y`. Ten focused cases passed after wiring the check through the scheduler `20261216T120919633Z-18675-2t3o0r`, including correct local and remote hits, invalid-entry execution and replacement, and an independent SQLite result.

These changes are newer than the q6 source cut.


## Parent Segment Boundary

The managed store previously treated every relative name beginning with two dots as a parent traversal. The workspace path check now rejects only an exact parent component (`..` or `..` followed by the native separator); output-entry authority applies the same boundary to its portable slash form. Names such as `..edition` and `...` are retained, while exact parent traversal remains refused.

The adjacent store path-boundary fixture is schema-validated and compares the portable cases with independent SQLite expressions. It exercises normal capture, publication, authorized lookup and restore, and a forged parent entry. The red focused run `20261216T122303563Z-62715-2hulkc` failed on `..edition`; green run `20261216T122320891Z-63067-pden7n` passed 19 assertions. Scheduler and remote authority were not modified by this cut.


## Bounded Local Entry Lookup

The local action cache reader now rejects missing, nonregular, oversized or changed entries as misses and uses the existing physical observation owner for no-follow, same-descriptor and path checks with bounded 64 KiB reads. It compares its initial and final name facts across the observation, refuses invalid UTF-8, retains genuine I/O failure reporting, and observes cancellation before and during read and after acceptance. The optional signal is passed through both flight reads and the two scheduler lookup sites. Remote paths and logical output authority are unchanged.

The neutral schema-backed adjacent fixture checks regular, missing, directory and symlink behavior against SQLite with issued test scratch. Red run `20261216T123141323Z-73022-zjpjxu` exposed the previous EISDIR throw. After implementation a sparse file one byte over the declared 256 MiB limit and malformed UTF-8 were added, along with pre-cancellation. Focused run `20261216T123301503Z-74397-31pfze` passed both local-store tests, 31 assertions. No oversized file was read by the old code.


## Local Lookup Paired Microbenchmark

The ticket helper `semio-lookup-paired-bench.ts` dynamically imported the actual q6 held-source store at `/Users/ueli/.lv/o/3f08/c/bdd9b31b53ac` and the live store, then used the same private 195-byte no-output action entry for both. After 10 warmups, 120 alternating-order pairs compared exact returned JSON for every lookup. Repo-gated Bun run `20261216T123504201Z-78588-y8uas0` completed with identical results: frozen median 0.234 ms and p95 0.396 ms; live physical-reader median 0.518 ms and p95 0.992 ms. The private fixture was deleted in finally.

This single-process, warm, one-entry microbenchmark measures a roughly 0.284 ms median and 0.596 ms p95 increase in this sample. It does not measure scheduler, disk-cold behavior, large entries, concurrent workload or platform differences. The frozen implementation was imported from the held q6 source cut, not the signed binary itself.

## Cache record shape and duplicate lookup

The shared schema now requires regular entries to have a digest and size, links to have a link target, and directories to carry path and mode. Other shape-specific fields are refused. Ajv and SQLite matched nine cases through live local lookup and remote archive admission. The scheduler also reuses the already checked single-flight result. A three-task cold run used nine local reads before the fix and six afterward. Existing warm restoration and single-flight launcher tests passed. The red invocation was `20261216T130504909Z-37607-somxp6`, with 30 focused tests and 238 assertions green in `20261216T130545311Z-38437-cx06pa`. These changes follow q7.
